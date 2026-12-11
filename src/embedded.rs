//! FFmpeg embutido no executável (preenchido na build de release).
//!
//! O `build.rs` empacota o FFmpeg num tar comprimido com zstd. Na primeira
//! execução ele é extraído para `%LOCALAPPDATA%\procrustes\ffmpeg\<hash>`
//! e reaproveitado nas próximas.

use std::io;
use std::path::{Path, PathBuf};

#[cfg(embedded_ffmpeg)]
static ARCHIVE: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/ffmpeg.tar.zst"));

const MARKER: &str = ".complete";

/// Extrai o arquivo `archive` (tar + zstd) para `dest`. Se `dest` já foi
/// extraído por completo antes, não faz nada.
pub fn extract_archive(archive: &[u8], dest: &Path) -> io::Result<()> {
    extract_once(archive, dest)?;
    remove_other_versions(dest);
    Ok(())
}

/// Apaga as extrações de versões anteriores do programa (cada build do
/// FFmpeg tem o próprio `<hash>`; sem isso, ~150 MB ficariam para trás a cada
/// atualização). Pastas temporárias de outra execução em andamento ficam.
fn remove_other_versions(dest: &Path) {
    let (Some(parent), Some(own)) = (dest.parent(), dest.file_name()) else {
        return;
    };
    let Ok(entries) = std::fs::read_dir(parent) else {
        return;
    };
    for entry in entries.flatten() {
        let name = entry.file_name();
        let in_progress = name.to_string_lossy().contains(".tmp-");
        if name != own && !in_progress && entry.path().is_dir() {
            let _ = std::fs::remove_dir_all(entry.path());
        }
    }
}

fn extract_once(archive: &[u8], dest: &Path) -> io::Result<()> {
    if dest.join(MARKER).exists() {
        return Ok(());
    }
    let parent = dest
        .parent()
        .ok_or_else(|| io::Error::other("destino sem pasta pai"))?;
    std::fs::create_dir_all(parent)?;
    let mut tmp_name = dest.file_name().unwrap_or_default().to_os_string();
    tmp_name.push(format!(".tmp-{}", std::process::id()));
    let tmp = parent.join(tmp_name);
    if tmp.exists() {
        std::fs::remove_dir_all(&tmp)?;
    }
    std::fs::create_dir_all(&tmp)?;
    let result = (|| {
        let decoder = ruzstd::decoding::StreamingDecoder::new(archive).map_err(io::Error::other)?;
        tar::Archive::new(decoder).unpack(&tmp)?;
        std::fs::write(tmp.join(MARKER), b"")?;
        install(&tmp, dest)
    })();
    if result.is_err() {
        let _ = std::fs::remove_dir_all(&tmp);
        // Outro processo pode ter terminado a extração ao mesmo tempo.
        if dest.join(MARKER).exists() {
            return Ok(());
        }
    }
    result
}

/// Põe a extração pronta (`tmp`) no lugar de `dest`. Se outra execução do
/// programa (aberto duas vezes seguidas) terminou primeiro, fica com a dela:
/// o FFmpeg daquela pasta pode estar rodando.
fn install(tmp: &Path, dest: &Path) -> io::Result<()> {
    if dest.join(MARKER).exists() {
        let _ = std::fs::remove_dir_all(tmp);
        return Ok(());
    }
    // Sobra de uma extração interrompida (sem o marcador): refaz.
    if dest.exists() {
        std::fs::remove_dir_all(dest)?;
    }
    std::fs::rename(tmp, dest)
}

/// Pasta com o FFmpeg embutido já extraído, ou `None` quando a build não
/// embute o FFmpeg.
pub fn embedded_dir() -> Option<io::Result<PathBuf>> {
    #[cfg(embedded_ffmpeg)]
    {
        let Some(base) = dirs::data_local_dir() else {
            return Some(Err(io::Error::other(
                "pasta de dados do usuário não encontrada",
            )));
        };
        let dest = base
            .join("procrustes")
            .join("ffmpeg")
            .join(env!("PROCRUSTES_FFMPEG_HASH"));
        Some(extract_archive(ARCHIVE, &dest).map(|()| dest))
    }
    #[cfg(not(embedded_ffmpeg))]
    {
        None
    }
}
