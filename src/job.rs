//! Processa um vídeo de ponta a ponta: analisa, comprime, confere e troca.

use crate::encode::{EncodeError, encode_two_pass};
use crate::paths::output_names;
use crate::plan::{PlanError, next_size_factor, plan_encode};
use crate::probe::{ProbeError, probe};
use crate::replace::{conflict_message, conflicts, replace_original};
use crate::size::format_mb;
use crate::tools::Tools;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};

pub use crate::replace::{SystemTrash, Trash};

/// Quantas vezes tentar de novo quando o resultado passa do limite.
pub const MAX_ATTEMPTS: u32 = 3;

const CORRUPT: &str = "o resultado ficou corrompido; o original não foi alterado";

#[derive(Debug, Clone, PartialEq)]
pub enum Status {
    Analyzing,
    Encoding { attempt: u32, progress: f32 },
}

#[derive(Debug, Clone, PartialEq)]
pub enum Outcome {
    Done {
        before: u64,
        after: u64,
        final_path: PathBuf,
    },
    AlreadyFits {
        size: u64,
    },
    Failed(String),
    Cancelled,
}

/// Comprime `path` para caber em `limit_bytes` e troca o original pelo
/// resultado. Em qualquer falha ou cancelamento o original fica intacto.
pub fn process_video(
    path: &Path,
    limit_bytes: u64,
    tools: &Tools,
    trash: &dyn Trash,
    cancel: &AtomicBool,
    on_status: &mut dyn FnMut(Status),
) -> Outcome {
    on_status(Status::Analyzing);
    let before = match std::fs::metadata(path) {
        Ok(m) if m.is_dir() => return Outcome::Failed(ProbeError::NotAVideo.to_string()),
        Ok(m) => m.len(),
        Err(e) => return Outcome::Failed(format!("não consegui ler o arquivo: {e}")),
    };
    // Analisa antes de dizer "já cabe": um arquivo pequeno que não é vídeo
    // precisa aparecer como erro, não como pronto para o Discord.
    let info = match probe(tools, path) {
        Ok(i) => i,
        Err(e) => return Outcome::Failed(e.to_string()),
    };
    if before <= limit_bytes {
        return Outcome::AlreadyFits { size: before };
    }
    let names = output_names(path);
    if conflicts(path, &names.final_path) {
        return Outcome::Failed(conflict_message(&names.final_path));
    }

    let temp = names.temp_path.as_path();
    let fail = |msg: String| {
        let _ = std::fs::remove_file(temp);
        Outcome::Failed(msg)
    };
    let cancelled = || {
        let _ = std::fs::remove_file(temp);
        Outcome::Cancelled
    };

    let mut factor = 1.0;
    let mut after = None;
    for attempt in 1..=MAX_ATTEMPTS {
        let plan = match plan_encode(&info, limit_bytes, factor, tools.has_zscale) {
            Ok(p) => p,
            Err(PlanError::TooLong) => {
                return fail(format!(
                    "vídeo longo demais para caber em {}",
                    format_mb(limit_bytes)
                ));
            }
        };
        on_status(Status::Encoding {
            attempt,
            progress: 0.0,
        });
        let encoded = encode_two_pass(
            tools,
            path,
            info.video_index,
            temp,
            names.container,
            &plan,
            info.duration_s,
            cancel,
            &mut |progress| on_status(Status::Encoding { attempt, progress }),
        );
        match encoded {
            Ok(()) => {}
            Err(EncodeError::Cancelled) => return cancelled(),
            Err(EncodeError::Failed(m)) => return fail(m),
        }
        let out = match probe(tools, temp) {
            Ok(o) => o,
            Err(_) => return fail(CORRUPT.to_string()),
        };
        let tolerance = (info.duration_s * 0.02).max(1.0);
        if (out.duration_s - info.duration_s).abs() > tolerance {
            return fail(CORRUPT.to_string());
        }
        if out.size_bytes <= limit_bytes {
            after = Some(out.size_bytes);
            break;
        }
        factor = next_size_factor(factor, limit_bytes, out.size_bytes);
    }
    let Some(after) = after else {
        return fail(format!(
            "não consegui deixar abaixo de {} depois de {MAX_ATTEMPTS} tentativas",
            format_mb(limit_bytes)
        ));
    };
    if cancel.load(Ordering::SeqCst) {
        return cancelled();
    }
    match replace_original(path, temp, &names.final_path, trash) {
        Ok(()) => Outcome::Done {
            before,
            after,
            final_path: names.final_path,
        },
        Err(e) if e.keep_temp => Outcome::Failed(e.message),
        Err(e) => fail(e.message),
    }
}

/// Roda `f` e transforma um panic em falha. Sem isso a fila ficaria
/// esperando para sempre um resultado que nunca chega.
pub fn catch_panic(f: impl FnOnce() -> Outcome) -> Outcome {
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)).unwrap_or_else(|payload| {
        let msg = payload
            .downcast_ref::<&str>()
            .map(|s| s.to_string())
            .or_else(|| payload.downcast_ref::<String>().cloned())
            .unwrap_or_else(|| "falha inesperada".to_string());
        Outcome::Failed(format!("erro interno: {msg}"))
    })
}
