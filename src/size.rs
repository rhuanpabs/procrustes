//! Conversão entre o limite em "MB" (MiB) e bytes, e formatação para a interface.

/// Um "MB" como o Windows e o Discord contam: 1024 × 1024 bytes.
pub const MIB: u64 = 1024 * 1024;

/// Converte o limite em MB (MiB) para bytes, arredondando para baixo.
pub fn limit_bytes(limit_mb: f64) -> u64 {
    (limit_mb * MIB as f64).floor() as u64
}

/// Formata um tamanho como "18,9 MB" (uma casa decimal, vírgula, base MiB).
pub fn format_mb(bytes: u64) -> String {
    format!("{:.1} MB", bytes as f64 / MIB as f64).replace('.', ",")
}
