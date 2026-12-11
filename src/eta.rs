//! Estimativa do tempo que falta para terminar de comprimir um vídeo.

use std::time::{Duration, Instant};

/// Acompanha o item sendo comprimido. O progresso vai de 0 a 1: a passada 1
/// ocupa 0 a 0,5 e a passada 2, 0,5 a 1. A passada 1 do x264 é bem mais
/// rápida que a 2, então a estimativa só sai na passada 2, medindo a
/// velocidade dela.
#[derive(Debug, Default, Clone)]
pub struct Eta {
    /// Item e tentativa acompanhados; mudou, recomeça.
    key: Option<(u64, u32)>,
    /// Quando a passada 2 foi vista pela primeira vez, e o progresso naquele momento.
    pass2_start: Option<(Instant, f32)>,
    /// A última atualização de progresso.
    last: Option<(Instant, f32)>,
}

/// Progresso mínimo na passada 2 antes de arriscar uma estimativa.
const MIN_PROGRESS: f32 = 0.02;
/// Tempo mínimo de passada 2 antes de arriscar uma estimativa.
const MIN_ELAPSED: Duration = Duration::from_secs(3);

impl Eta {
    /// Registra o progresso de `id` na tentativa `attempt`.
    pub fn update(&mut self, id: u64, attempt: u32, progress: f32, now: Instant) {
        if self.key != Some((id, attempt)) {
            *self = Eta {
                key: Some((id, attempt)),
                ..Eta::default()
            };
        }
        if progress >= 0.5 && self.pass2_start.is_none() {
            self.pass2_start = Some((now, progress));
        }
        self.last = Some((now, progress));
    }

    /// Quanto falta para `id` terminar a tentativa `attempt`, se já dá para estimar.
    pub fn remaining(&self, id: u64, attempt: u32, now: Instant) -> Option<Duration> {
        if self.key != Some((id, attempt)) {
            return None;
        }
        let (start, p0) = self.pass2_start?;
        let (at, p) = self.last?;
        let elapsed = at.saturating_duration_since(start);
        let done = p - p0;
        if done < MIN_PROGRESS || elapsed < MIN_ELAPSED {
            return None;
        }
        let per_unit = elapsed.as_secs_f32() / done;
        let total = Duration::from_secs_f32(((1.0 - p).max(0.0) * per_unit).min(86_400.0));
        Some(total.saturating_sub(now.saturating_duration_since(at)))
    }
}

/// "~2 min", "~45 s"...
pub fn format_remaining(d: Duration) -> String {
    let s = d.as_secs_f32().round() as u64;
    if s < 10 {
        "alguns segundos".to_string()
    } else if s < 60 {
        format!("~{} s", (s + 2) / 5 * 5)
    } else if s < 3600 {
        format!("~{} min", (s + 30) / 60)
    } else {
        let m = (s + 30) / 60;
        format!("~{} h {:02} min", m / 60, m % 60)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn so_estima_na_passada_2() {
        let t0 = Instant::now();
        let mut eta = Eta::default();
        eta.update(1, 1, 0.2, t0);
        eta.update(1, 1, 0.45, t0 + Duration::from_secs(10));
        assert_eq!(eta.remaining(1, 1, t0 + Duration::from_secs(10)), None);
    }

    #[test]
    fn usa_a_velocidade_da_passada_2() {
        let t0 = Instant::now();
        let mut eta = Eta::default();
        eta.update(1, 1, 0.5, t0);
        // 0,1 de progresso em 10 s: faltam 0,4 → 40 s.
        let t1 = t0 + Duration::from_secs(10);
        eta.update(1, 1, 0.6, t1);
        let left = eta.remaining(1, 1, t1).unwrap().as_secs_f32();
        assert!((left - 40.0).abs() < 0.1, "{left}");
        // Sem progresso novo, a contagem continua descendo.
        let left = eta.remaining(1, 1, t1 + Duration::from_secs(5)).unwrap();
        assert!((left.as_secs_f32() - 35.0).abs() < 0.1);
    }

    #[test]
    fn recomeca_em_outra_tentativa() {
        let t0 = Instant::now();
        let mut eta = Eta::default();
        eta.update(1, 1, 0.5, t0);
        eta.update(1, 1, 0.8, t0 + Duration::from_secs(10));
        eta.update(1, 2, 0.1, t0 + Duration::from_secs(11));
        assert_eq!(eta.remaining(1, 2, t0 + Duration::from_secs(11)), None);
        assert_eq!(eta.remaining(1, 1, t0 + Duration::from_secs(11)), None);
    }

    #[test]
    fn formata() {
        assert_eq!(format_remaining(Duration::from_secs(4)), "alguns segundos");
        assert_eq!(format_remaining(Duration::from_secs(43)), "~45 s");
        assert_eq!(format_remaining(Duration::from_secs(89)), "~1 min");
        assert_eq!(format_remaining(Duration::from_secs(95)), "~2 min");
        assert_eq!(
            format_remaining(Duration::from_secs(3 * 3600 + 5 * 60)),
            "~3 h 05 min"
        );
    }
}
