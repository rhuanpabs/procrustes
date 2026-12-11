//! Localiza o ffmpeg/ffprobe e cria processos sem janela de console.

use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::Arc;
use std::thread::JoinHandle;

/// Caminhos do ffmpeg e do ffprobe que o programa vai usar.
#[derive(Debug, Clone)]
pub struct Tools {
    pub ffmpeg: PathBuf,
    pub ffprobe: PathBuf,
    /// O FFmpeg tem o filtro `zscale` (necessário para converter HDR).
    pub has_zscale: bool,
}

/// Cria um `Command` que não abre janela de console no Windows.
pub fn hidden_command(program: &Path) -> Command {
    let mut cmd = Command::new(program);
    cmd.stdin(Stdio::null());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        cmd.creation_flags(CREATE_NO_WINDOW);
    }
    cmd
}

fn exe(name: &str) -> String {
    format!("{name}{}", std::env::consts::EXE_SUFFIX)
}

impl Tools {
    /// Procura o FFmpeg: embutido no executável, ao lado do `.exe` e, por
    /// último, no PATH.
    pub fn locate() -> Result<Tools, String> {
        let mut candidates: Vec<(PathBuf, PathBuf)> = Vec::new();
        if let Some(dir) = crate::embedded::embedded_dir() {
            let dir = dir.map_err(|e| format!("não consegui preparar o FFmpeg embutido: {e}"))?;
            candidates.push((dir.join(exe("ffmpeg")), dir.join(exe("ffprobe"))));
        }
        if let Some(dir) = std::env::current_exe()
            .ok()
            .and_then(|p| p.parent().map(Path::to_path_buf))
        {
            let ffmpeg = dir.join(exe("ffmpeg"));
            let ffprobe = dir.join(exe("ffprobe"));
            if ffmpeg.is_file() && ffprobe.is_file() {
                candidates.push((ffmpeg, ffprobe));
            }
        }
        candidates.push((PathBuf::from(exe("ffmpeg")), PathBuf::from(exe("ffprobe"))));

        for (ffmpeg, ffprobe) in candidates {
            if let Ok(tools) = Tools::from_paths(ffmpeg, ffprobe) {
                return Ok(tools);
            }
        }
        Err("FFmpeg não encontrado".to_string())
    }

    /// Valida os dois programas e detecta se o filtro `zscale` existe.
    pub fn from_paths(ffmpeg: PathBuf, ffprobe: PathBuf) -> Result<Tools, String> {
        for program in [&ffmpeg, &ffprobe] {
            let ok = hidden_command(program)
                .arg("-version")
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .status()
                .map(|s| s.success())
                .unwrap_or(false);
            if !ok {
                return Err(format!(
                    "FFmpeg não encontrado ({} não funciona)",
                    program.display()
                ));
            }
        }
        let filters = hidden_command(&ffmpeg)
            .args(["-hide_banner", "-filters"])
            .stderr(Stdio::null())
            .output()
            .map(|o| String::from_utf8_lossy(&o.stdout).into_owned())
            .unwrap_or_default();
        let has_zscale = filters
            .lines()
            .any(|l| l.split_whitespace().nth(1) == Some("zscale"));
        Ok(Tools {
            ffmpeg,
            ffprobe,
            has_zscale,
        })
    }
}

/// O FFmpeg sendo preparado numa thread. Na primeira execução o FFmpeg
/// embutido é extraído (~12 s); assim a janela abre na hora.
pub enum ToolsState {
    Loading(JoinHandle<Result<Tools, String>>),
    Ready(Arc<Tools>),
    Failed(String),
}

impl ToolsState {
    /// Começa a preparar o FFmpeg com `locate` (normalmente [`Tools::locate`]).
    pub fn start(locate: impl FnOnce() -> Result<Tools, String> + Send + 'static) -> ToolsState {
        ToolsState::Loading(std::thread::spawn(locate))
    }

    /// Confere, sem esperar, se a preparação terminou.
    pub fn poll(&mut self) {
        if let ToolsState::Loading(handle) = self
            && handle.is_finished()
        {
            self.wait();
        }
    }

    /// Espera a preparação terminar (ao fechar a janela, para não deixar a
    /// extração do FFmpeg pela metade).
    pub fn wait(&mut self) {
        let placeholder = ToolsState::Failed(String::new());
        let ToolsState::Loading(handle) = std::mem::replace(self, placeholder) else {
            return;
        };
        *self = match handle.join() {
            Ok(Ok(tools)) => ToolsState::Ready(Arc::new(tools)),
            Ok(Err(msg)) => ToolsState::Failed(msg),
            Err(_) => ToolsState::Failed("erro interno ao preparar o FFmpeg".to_string()),
        };
    }
}
