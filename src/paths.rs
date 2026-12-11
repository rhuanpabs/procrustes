//! Nomes do arquivo final e do temporário para cada vídeo.

use std::path::{Path, PathBuf};

/// Contêiner do arquivo de saída.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Container {
    Mp4,
    Mov,
}

impl Container {
    /// Nome do formato para o `-f` do FFmpeg.
    pub fn ffmpeg_format(self) -> &'static str {
        match self {
            Container::Mp4 => "mp4",
            Container::Mov => "mov",
        }
    }

    /// Extensão usada no arquivo temporário.
    pub fn extension(self) -> &'static str {
        self.ffmpeg_format()
    }
}

/// Onde o resultado vai parar e onde ele é escrito antes da troca.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OutputNames {
    pub final_path: PathBuf,
    pub temp_path: PathBuf,
    pub container: Container,
}

/// `.mp4` e `.mov` mantêm o nome exato; qualquer outra extensão vira `.mp4`
/// com o mesmo nome base. O temporário fica na mesma pasta, para que a troca
/// final seja um simples rename no mesmo disco.
pub fn output_names(input: &Path) -> OutputNames {
    let ext = input
        .extension()
        .map(|e| e.to_string_lossy().to_lowercase())
        .unwrap_or_default();
    let (final_path, container) = match ext.as_str() {
        "mp4" => (input.to_path_buf(), Container::Mp4),
        "mov" => (input.to_path_buf(), Container::Mov),
        _ => (input.with_extension("mp4"), Container::Mp4),
    };
    let mut temp_name = input.file_stem().unwrap_or_default().to_os_string();
    temp_name.push(".procrustes-tmp.");
    temp_name.push(container.extension());
    let temp_path = input.with_file_name(temp_name);
    OutputNames {
        final_path,
        temp_path,
        container,
    }
}
