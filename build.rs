//! - No Windows: grava o ícone, o nome e a versão nas propriedades do `.exe`.
//! - Com `PROCRUSTES_FFMPEG_DIR`: embute o FFmpeg (tar + zstd) no executável.

use sha2::{Digest, Sha256};
use std::env;
use std::path::{Path, PathBuf};

fn main() {
    println!("cargo::rustc-check-cfg=cfg(embedded_ffmpeg)");
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-env-changed=PROCRUSTES_FFMPEG_DIR");

    if env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        windows_resource();
    }
    if let Some(dir) = env::var_os("PROCRUSTES_FFMPEG_DIR") {
        embed_ffmpeg(Path::new(&dir));
    }
}

fn windows_resource() {
    // Gerado por assets/icon.ps1.
    println!("cargo:rerun-if-changed=assets/procrustes.ico");
    let mut res = winresource::WindowsResource::new();
    res.set_icon("assets/procrustes.ico");
    res.set("FileDescription", "Procrustes");
    res.set("ProductName", "Procrustes");
    res.set("OriginalFilename", "procrustes.exe");
    if let Err(e) = res.compile() {
        if cfg!(windows) {
            panic!("falha ao gravar o ícone e a versão no .exe: {e}");
        }
        println!("cargo:warning=ícone e versão não gravados no .exe: {e}");
    }
}

fn embed_ffmpeg(dir: &Path) {
    println!("cargo:rerun-if-changed={}", dir.display());
    let mut files: Vec<PathBuf> = std::fs::read_dir(dir)
        .unwrap_or_else(|e| panic!("PROCRUSTES_FFMPEG_DIR inválido ({}): {e}", dir.display()))
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.is_file())
        .filter(|p| {
            !p.file_name()
                .unwrap()
                .to_string_lossy()
                .to_lowercase()
                .starts_with("ffplay")
        })
        .collect();
    files.sort();
    let exe = env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows");
    let suffix = if exe { ".exe" } else { "" };
    for needed in ["ffmpeg", "ffprobe"] {
        let name = format!("{needed}{suffix}");
        assert!(
            files
                .iter()
                .any(|f| f.file_name().unwrap() == name.as_str()),
            "{name} não está em {}",
            dir.display()
        );
    }

    let mut tar_bytes = Vec::new();
    {
        let mut builder = tar::Builder::new(&mut tar_bytes);
        builder.follow_symlinks(true);
        for f in &files {
            builder
                .append_path_with_name(f, f.file_name().unwrap())
                .expect("falha ao empacotar o FFmpeg");
        }
        builder.finish().expect("falha ao empacotar o FFmpeg");
    }
    let threads = std::thread::available_parallelism().map_or(1, |n| n.get() as u32);
    let mut encoder =
        zstd::stream::Encoder::new(Vec::new(), 19).expect("falha ao comprimir o FFmpeg");
    encoder
        .multithread(threads)
        .expect("falha ao comprimir o FFmpeg");
    std::io::Write::write_all(&mut encoder, &tar_bytes).expect("falha ao comprimir o FFmpeg");
    let compressed = encoder.finish().expect("falha ao comprimir o FFmpeg");
    let hash = Sha256::digest(&compressed);
    let hex: String = hash.iter().take(8).map(|b| format!("{b:02x}")).collect();

    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap()).join("ffmpeg.tar.zst");
    std::fs::write(&out, &compressed).expect("falha ao gravar o FFmpeg empacotado");
    println!("cargo:rustc-cfg=embedded_ffmpeg");
    println!("cargo:rustc-env=PROCRUSTES_FFMPEG_HASH={hex}");
}
