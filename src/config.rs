//! Limite escolhido pelo usuário, salvo entre execuções.

use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

pub const DEFAULT_LIMIT_MB: f64 = 19.0;
pub const MIN_LIMIT_MB: f64 = 1.0;
pub const MAX_LIMIT_MB: f64 = 2000.0;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Config {
    pub limit_mb: f64,
}

impl Default for Config {
    fn default() -> Self {
        Config {
            limit_mb: DEFAULT_LIMIT_MB,
        }
    }
}

/// Lê a configuração. Arquivo ausente ou inválido dá o padrão (19 MB).
pub fn load_from(path: &Path) -> Config {
    let cfg: Config = std::fs::read_to_string(path)
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default();
    let limit_mb = if cfg.limit_mb.is_finite() {
        cfg.limit_mb.clamp(MIN_LIMIT_MB, MAX_LIMIT_MB)
    } else {
        DEFAULT_LIMIT_MB
    };
    Config { limit_mb }
}

/// Salva a configuração, criando a pasta se precisar.
pub fn save_to(path: &Path, cfg: &Config) -> std::io::Result<()> {
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    let json = serde_json::to_string_pretty(cfg).map_err(std::io::Error::other)?;
    std::fs::write(path, json)
}

/// `%APPDATA%\procrustes\config.json` no Windows.
pub fn default_path() -> Option<PathBuf> {
    dirs::config_dir().map(|d| d.join("procrustes").join("config.json"))
}
