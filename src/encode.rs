//! Comprime com x264 em duas passadas, com progresso e cancelamento.

use crate::paths::Container;
use crate::plan::EncodePlan;
use crate::tools::{Tools, hidden_command};
use std::collections::VecDeque;
use std::ffi::OsString;
use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::process::{Child, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{RecvTimeoutError, channel};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

/// Sem nenhuma linha de progresso por esse tempo, o FFmpeg é considerado
/// travado e é encerrado.
pub const STALL_TIMEOUT: Duration = Duration::from_secs(120);

/// Converte HDR (PQ/HLG) para SDR BT.709 antes de reduzir para 8 bits.
pub const TONEMAP_CHAIN: &str = "zscale=t=linear:npl=100,format=gbrpf32le,zscale=p=bt709,tonemap=tonemap=hable:desat=0,zscale=t=bt709:m=bt709:r=tv";

#[derive(Debug, Clone, PartialEq)]
pub enum EncodeError {
    Cancelled,
    Failed(String),
}

/// Cadeia de filtros de vídeo: [tonemap,] escala, [fps,] 8 bits 4:2:0.
pub fn video_filter(plan: &EncodePlan) -> String {
    let mut parts: Vec<String> = Vec::new();
    if plan.tonemap {
        parts.push(TONEMAP_CHAIN.to_string());
    }
    // accurate_rnd e full_chroma_int: escala a cor com a mesma precisão do brilho.
    parts.push(format!(
        "scale={}:{}:flags=lanczos+accurate_rnd+full_chroma_int",
        plan.width, plan.height
    ));
    if let Some(fps) = plan.fps_cap {
        parts.push(format!("fps={fps}"));
    }
    parts.push("format=yuv420p".to_string());
    parts.join(",")
}

/// Argumentos do FFmpeg para uma das duas passadas. A passada 1 não grava
/// arquivo (`output = None`); a passada 2 grava `output` no contêiner dado.
pub fn pass_args(
    input: &Path,
    video_index: usize,
    plan: &EncodePlan,
    pass: u8,
    passlog: &Path,
    output: Option<(&Path, Container)>,
) -> Vec<OsString> {
    let mut a: Vec<OsString> = Vec::new();
    let mut push = |items: &[&str]| a.extend(items.iter().map(OsString::from));
    push(&[
        "-hide_banner",
        "-nostdin",
        "-y",
        "-v",
        "error",
        "-progress",
        "pipe:1",
        "-nostats",
        "-i",
    ]);
    a.push(input.as_os_str().to_owned());
    let video_kbps = format!("{}k", plan.video_kbps);
    let map = format!("0:{video_index}");
    let filter = video_filter(plan);
    let pass_s = pass.to_string();
    let keyint = plan.keyint.to_string();
    a.extend(
        [
            "-map",
            &map,
            "-vf",
            &filter,
            "-fps_mode",
            "vfr",
            "-c:v",
            "libx264",
            // veryslow: o melhor que o x264 consegue por byte (o placebo quase
            // não ganha nada e demora muito mais).
            "-preset",
            "veryslow",
            // aq-mode=3 tira bits de áreas onde não fazem falta e protege
            // cenas escuras e degradês, que viram blocos em bitrate baixo.
            // ref=8 mantém a compatibilidade de decodificação (o veryslow
            // usaria 16, com ganho mínimo).
            "-x264-params",
            "aq-mode=3:ref=8",
            "-g",
            &keyint,
            "-b:v",
            &video_kbps,
            "-pix_fmt",
            "yuv420p",
            "-profile:v",
            "high",
            // Só no vídeo: o FFmpeg novo aplicaria a passada 2 também ao
            // AAC, que falharia procurando um log da passada 1 que não existe.
            "-pass:v",
            &pass_s,
            "-passlogfile:v",
        ]
        .iter()
        .map(OsString::from),
    );
    a.push(passlog.as_os_str().to_owned());
    match output {
        None => a.extend(
            ["-an", "-sn", "-dn", "-f", "null", "-"]
                .iter()
                .map(OsString::from),
        ),
        Some((out, container)) => {
            match (plan.audio_kbps, plan.audio_tracks.as_slice()) {
                (Some(kbps), tracks @ [first, rest @ ..]) => {
                    if rest.is_empty() {
                        a.extend(["-map".into(), format!("0:a:{first}").into()]);
                    } else {
                        // O Discord só toca uma faixa: mistura todas (jogo + microfone).
                        let inputs: String = tracks.iter().map(|i| format!("[0:a:{i}]")).collect();
                        let mix = format!("{inputs}amix=inputs={}:normalize=0[aout]", tracks.len());
                        a.extend(["-filter_complex".into(), mix.into()]);
                        a.extend(["-map", "[aout]"].iter().map(OsString::from));
                    }
                    let b = format!("{kbps}k");
                    a.extend(
                        ["-c:a", "aac", "-b:a", &b, "-ac", "2"]
                            .iter()
                            .map(OsString::from),
                    );
                }
                _ => a.push("-an".into()),
            }
            a.extend(
                [
                    "-sn",
                    "-dn",
                    "-map_chapters",
                    "-1",
                    "-movflags",
                    "+faststart",
                    "-f",
                    container.ffmpeg_format(),
                ]
                .iter()
                .map(OsString::from),
            );
            a.push(out.as_os_str().to_owned());
        }
    }
    a
}

/// Lê os segundos já processados de uma linha do `-progress` do FFmpeg.
pub fn parse_progress_line(line: &str) -> Option<f64> {
    let us: i64 = line.trim().strip_prefix("out_time_us=")?.parse().ok()?;
    (us >= 0).then(|| us as f64 / 1_000_000.0)
}

fn passlog_prefix() -> PathBuf {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    std::env::temp_dir().join(format!("procrustes-{}-{nanos}", std::process::id()))
}

fn remove_passlogs(prefix: &Path) {
    let (Some(dir), Some(name)) = (prefix.parent(), prefix.file_name()) else {
        return;
    };
    let name = name.to_string_lossy().into_owned();
    if let Ok(entries) = std::fs::read_dir(dir) {
        for e in entries.flatten() {
            if e.file_name().to_string_lossy().starts_with(&name) {
                let _ = std::fs::remove_file(e.path());
            }
        }
    }
}

fn kill(child: &mut Child) {
    let _ = child.kill();
    let _ = child.wait();
}

fn run_pass(
    tools: &Tools,
    args: Vec<OsString>,
    duration_s: f64,
    cancel: &AtomicBool,
    on_fraction: &mut dyn FnMut(f64),
    stall_timeout: Duration,
) -> Result<(), EncodeError> {
    if cancel.load(Ordering::SeqCst) {
        return Err(EncodeError::Cancelled);
    }
    let mut child = hidden_command(&tools.ffmpeg)
        .args(args)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| EncodeError::Failed(format!("não consegui iniciar o FFmpeg: {e}")))?;
    crate::kill_on_exit::bind_to_program(&child);

    let stderr = child.stderr.take().expect("stderr com pipe");
    let stderr_thread = std::thread::spawn(move || {
        let mut tail: VecDeque<String> = VecDeque::new();
        let mut reader = BufReader::new(stderr);
        let mut buf = Vec::new();
        while reader.read_until(b'\n', &mut buf).unwrap_or(0) > 0 {
            let line = String::from_utf8_lossy(&buf).trim().to_string();
            if !line.is_empty() {
                tail.push_back(line);
                if tail.len() > 20 {
                    tail.pop_front();
                }
            }
            buf.clear();
        }
        tail
    });

    let stdout = child.stdout.take().expect("stdout com pipe");
    let (tx, rx) = channel::<String>();
    std::thread::spawn(move || {
        for line in BufReader::new(stdout).lines().map_while(Result::ok) {
            if tx.send(line).is_err() {
                break;
            }
        }
    });
    let mut last_activity = Instant::now();
    loop {
        if cancel.load(Ordering::SeqCst) {
            kill(&mut child);
            let _ = stderr_thread.join();
            return Err(EncodeError::Cancelled);
        }
        match rx.recv_timeout(Duration::from_millis(200)) {
            Ok(line) => {
                last_activity = Instant::now();
                if let Some(t) = parse_progress_line(&line) {
                    on_fraction((t / duration_s).clamp(0.0, 1.0));
                }
            }
            Err(RecvTimeoutError::Disconnected) => break,
            Err(RecvTimeoutError::Timeout) => {
                if last_activity.elapsed() >= stall_timeout {
                    kill(&mut child);
                    let _ = stderr_thread.join();
                    return Err(EncodeError::Failed(
                        "o FFmpeg travou e foi encerrado".to_string(),
                    ));
                }
            }
        }
    }
    let status = child
        .wait()
        .map_err(|e| EncodeError::Failed(format!("o FFmpeg falhou: {e}")))?;
    let tail = stderr_thread.join().unwrap_or_default();
    if cancel.load(Ordering::SeqCst) {
        return Err(EncodeError::Cancelled);
    }
    if !status.success() {
        let last = tail
            .iter()
            .rev()
            .find(|l| !l.is_empty())
            .cloned()
            .unwrap_or_else(|| format!("código de saída {status}"));
        return Err(EncodeError::Failed(format!("o FFmpeg falhou: {last}")));
    }
    Ok(())
}

/// Comprime `input` para `output` em duas passadas. O progresso vai de 0.0 a
/// 1.0 (passada 1 de 0 a 0,5; passada 2 de 0,5 a 1) e nunca volta.
#[allow(clippy::too_many_arguments)]
pub fn encode_two_pass(
    tools: &Tools,
    input: &Path,
    video_index: usize,
    output: &Path,
    container: Container,
    plan: &EncodePlan,
    duration_s: f64,
    cancel: &AtomicBool,
    on_progress: &mut dyn FnMut(f32),
) -> Result<(), EncodeError> {
    let passlog = passlog_prefix();
    let mut last = 0.0f32;
    let mut report = |p: f64| {
        let p = (p as f32).max(last);
        last = p;
        on_progress(p);
    };
    let result = (|| {
        let a1 = pass_args(input, video_index, plan, 1, &passlog, None);
        run_pass(
            tools,
            a1,
            duration_s,
            cancel,
            &mut |f| report(f * 0.5),
            STALL_TIMEOUT,
        )?;
        report(0.5);
        let a2 = pass_args(
            input,
            video_index,
            plan,
            2,
            &passlog,
            Some((output, container)),
        );
        run_pass(
            tools,
            a2,
            duration_s,
            cancel,
            &mut |f| report(0.5 + f * 0.5),
            STALL_TIMEOUT,
        )?;
        report(1.0);
        Ok(())
    })();
    remove_passlogs(&passlog);
    result
}
