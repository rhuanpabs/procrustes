//! Troca segura: o original vai para a Lixeira e o resultado assume o nome.

use std::path::Path;
use std::time::Duration;

/// Quantas vezes tentar mandar para a Lixeira ou renomear antes de desistir.
const BUSY_ATTEMPTS: u32 = 10;
const BUSY_DELAY: Duration = Duration::from_millis(300);

/// O Explorer (miniaturas e painel de visualização), o antivírus e o
/// OneDrive costumam segurar por um instante um vídeo recém-gravado. Tenta
/// de novo por até ~3 segundos antes de desistir.
fn retry_while_busy<T>(mut op: impl FnMut() -> std::io::Result<T>) -> std::io::Result<T> {
    let mut attempt = 1;
    loop {
        match op() {
            Err(_) if attempt < BUSY_ATTEMPTS => {
                attempt += 1;
                std::thread::sleep(BUSY_DELAY);
            }
            result => return result,
        }
    }
}

/// Para onde vai o arquivo original. Os testes usam uma lixeira falsa.
pub trait Trash {
    fn trash(&self, path: &Path) -> std::io::Result<()>;
}

/// A Lixeira do sistema (Lixeira do Windows).
pub struct SystemTrash;

impl Trash for SystemTrash {
    fn trash(&self, path: &Path) -> std::io::Result<()> {
        trash::delete(path).map_err(std::io::Error::other)
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct ReplaceError {
    pub message: String,
    /// O temporário é o único resultado que sobrou e não pode ser apagado.
    pub keep_temp: bool,
}

fn display_name(path: &Path) -> String {
    path.file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_else(|| path.display().to_string())
}

/// Indica se `final_path` é outro arquivo que já existe (e seria sobrescrito).
pub fn conflicts(original: &Path, final_path: &Path) -> bool {
    final_path != original && final_path.exists()
}

/// Mensagem de conflito com um arquivo que já existe.
pub fn conflict_message(final_path: &Path) -> String {
    format!(
        "já existe outro arquivo chamado {}",
        display_name(final_path)
    )
}

/// Manda o original para a Lixeira, renomeia o temporário para o nome final e
/// copia a data de modificação do original.
pub fn replace_original(
    original: &Path,
    temp: &Path,
    final_path: &Path,
    trash: &dyn Trash,
) -> Result<(), ReplaceError> {
    if conflicts(original, final_path) {
        return Err(ReplaceError {
            message: conflict_message(final_path),
            keep_temp: false,
        });
    }
    let mtime = std::fs::metadata(original).and_then(|m| m.modified()).ok();
    retry_while_busy(|| trash.trash(original)).map_err(|e| ReplaceError {
        message: format!("não consegui mandar o original para a Lixeira: {e}"),
        keep_temp: false,
    })?;
    retry_while_busy(|| std::fs::rename(temp, final_path)).map_err(|e| ReplaceError {
        message: format!(
            "o original foi para a Lixeira, mas não consegui renomear o resultado ({e}); o vídeo comprimido está em {}",
            temp.display()
        ),
        keep_temp: true,
    })?;
    if let Some(mtime) = mtime {
        let _ = open_for_times(final_path).and_then(|f| f.set_modified(mtime));
    }
    Ok(())
}

/// Abre o arquivo só para mudar a data. No Windows pede apenas
/// FILE_WRITE_ATTRIBUTES, que não esbarra no Explorer ou no antivírus que
/// estejam lendo o vídeo recém-criado (pedir escrita esbarraria).
fn open_for_times(path: &Path) -> std::io::Result<std::fs::File> {
    let mut options = std::fs::File::options();
    #[cfg(windows)]
    {
        use std::os::windows::fs::OpenOptionsExt;
        const FILE_WRITE_ATTRIBUTES: u32 = 0x0100;
        options.access_mode(FILE_WRITE_ATTRIBUTES);
    }
    #[cfg(not(windows))]
    options.write(true);
    options.open(path)
}
