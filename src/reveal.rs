//! Abre a pasta de um arquivo, já com ele selecionado.

use std::path::Path;

/// Mostra `path` no Explorer (em outros sistemas, só abre a pasta).
pub fn reveal(path: &Path) -> std::io::Result<()> {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        // O Explorer só entende as aspas logo depois da vírgula; o escape
        // padrão do Rust poria aspas em volta do argumento inteiro.
        std::process::Command::new("explorer.exe")
            .raw_arg(format!("/select,\"{}\"", path.display()))
            .spawn()?;
    }
    #[cfg(not(windows))]
    {
        let dir = path
            .parent()
            .filter(|d| !d.as_os_str().is_empty())
            .unwrap_or(Path::new("."));
        let mut child = std::process::Command::new("xdg-open").arg(dir).spawn()?;
        std::thread::spawn(move || child.wait());
    }
    Ok(())
}
