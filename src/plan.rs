//! Decide bitrate, resolução e fps para o vídeo caber no limite.

use crate::probe::VideoInfo;

/// Folga para o contêiner e as variações do encoder.
pub const SAFETY: f64 = 0.96;
/// Bitrates de áudio possíveis, do melhor para o menor.
pub const AUDIO_STEPS_KBPS: [u32; 3] = [128, 96, 64];
/// Fatia máxima do orçamento que o áudio pode ocupar antes de descer um degrau.
pub const AUDIO_MAX_SHARE: f64 = 0.15;
/// Abaixo disso o vídeo fica inassistível.
pub const MIN_VIDEO_KBPS: f64 = 100.0;
/// Densidade mínima (bits por pixel por quadro) para manter uma resolução.
/// Medido com VMAF (x264 veryslow, vídeo com textura e granulação): a
/// 600 kbit/s o melhor foi 540p (0,039 bpp; 480p e 630p perdem) e a
/// 1500 kbit/s foi 720p (0,054 bpp; 900p, com 0,035, já perde). Abaixo
/// disso compensa reduzir a resolução.
pub const BPP_MIN: f64 = 0.035;
/// Degraus do lado menor do vídeo (a altura, num vídeo horizontal). Degraus
/// próximos deixam escolher a maior resolução que o orçamento aguenta.
pub const SHORT_SIDE_LADDER: [u32; 8] = [1440, 1080, 900, 720, 630, 540, 480, 360];
/// Intervalo entre quadros-chave, em segundos. Mais espaçados sobram mais
/// bits para os outros quadros; 10 s ainda deixa pular no vídeo sem demora.
pub const KEYINT_SECONDS: f64 = 10.0;
/// fps máximo quando falta orçamento.
pub const FPS_CAP: u32 = 30;

#[derive(Debug, Clone, PartialEq)]
pub struct EncodePlan {
    pub video_kbps: u32,
    pub audio_kbps: Option<u32>,
    /// Faixas de áudio de entrada; mais de uma são misturadas numa só.
    pub audio_tracks: Vec<usize>,
    pub width: u32,
    pub height: u32,
    pub fps_cap: Option<u32>,
    /// Máximo de quadros entre dois quadros-chave.
    pub keyint: u32,
    pub tonemap: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub enum PlanError {
    TooLong,
}

fn even(x: f64) -> u32 {
    let v = x.round().max(2.0) as u32;
    (v / 2 * 2).max(2)
}

/// Calcula o plano de compressão. `size_factor` começa em 1.0 e diminui a cada
/// nova tentativa (veja [`next_size_factor`]).
pub fn plan_encode(
    info: &VideoInfo,
    limit_bytes: u64,
    size_factor: f64,
    can_tonemap: bool,
) -> Result<EncodePlan, PlanError> {
    let total_bps = limit_bytes as f64 * 8.0 * SAFETY * size_factor / info.duration_s;
    let audio_kbps = info.has_audio.then(|| {
        AUDIO_STEPS_KBPS
            .iter()
            .copied()
            .find(|a| *a as f64 * 1000.0 <= AUDIO_MAX_SHARE * total_bps)
            .unwrap_or(64)
    });
    let video_bps = total_bps - audio_kbps.unwrap_or(0) as f64 * 1000.0;
    if video_bps < MIN_VIDEO_KBPS * 1000.0 {
        return Err(PlanError::TooLong);
    }

    let (w, h) = (info.width, info.height);
    let short = w.min(h);
    let long = w.max(h);
    let mut candidates = vec![short];
    candidates.extend(SHORT_SIDE_LADDER.iter().copied().filter(|s| *s < short));

    let dims_for = |s: u32| -> (u32, u32) {
        if s == short {
            return (even(w as f64), even(h as f64));
        }
        let other = even(long as f64 * s as f64 / short as f64);
        if w >= h { (other, s) } else { (s, other) }
    };
    let bpp = |(dw, dh): (u32, u32), fps: f64| video_bps / (dw as f64 * dh as f64 * fps);
    let cap = (info.fps > FPS_CAP as f64).then_some(FPS_CAP);

    let mut chosen = None;
    for s in &candidates {
        let dims = dims_for(*s);
        if bpp(dims, info.fps) >= BPP_MIN {
            chosen = Some((dims, None));
            break;
        }
        if cap.is_some() && bpp(dims, FPS_CAP as f64) >= BPP_MIN {
            chosen = Some((dims, cap));
            break;
        }
    }
    let ((width, height), fps_cap) =
        chosen.unwrap_or_else(|| (dims_for(*candidates.last().unwrap()), cap));
    let out_fps = fps_cap.map_or(info.fps, |c| info.fps.min(c as f64));
    // O padrão do x264 (250) é o piso: vídeos a 30 fps ganham 300.
    let keyint = (out_fps * KEYINT_SECONDS).round().clamp(250.0, 1200.0) as u32;

    Ok(EncodePlan {
        video_kbps: (video_bps / 1000.0).floor() as u32,
        audio_kbps,
        audio_tracks: if info.has_audio {
            info.audio_tracks.clone()
        } else {
            Vec::new()
        },
        width,
        height,
        fps_cap,
        keyint,
        tonemap: info.hdr && can_tonemap,
    })
}

/// Fator para a próxima tentativa quando o resultado passou do limite.
pub fn next_size_factor(current: f64, limit_bytes: u64, actual_bytes: u64) -> f64 {
    current * limit_bytes as f64 / actual_bytes as f64 * 0.98
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::size::MIB;

    fn video(width: u32, height: u32, fps: f64, duration_s: f64) -> VideoInfo {
        VideoInfo {
            duration_s,
            width,
            height,
            fps,
            has_audio: true,
            audio_tracks: vec![0],
            hdr: false,
            video_index: 0,
            size_bytes: 500 * MIB,
        }
    }

    #[test]
    fn video_longo_desce_resolucao_e_fps() {
        // 3 min de 1080p60 em 20 MB: ~0,8 Mbit/s.
        let plan = plan_encode(&video(1920, 1080, 60.0, 180.0), 20 * MIB, 1.0, false).unwrap();
        assert_eq!(plan.fps_cap, Some(30));
        assert!(plan.height < 1080 && plan.height >= 480, "{plan:?}");
        assert_eq!(plan.width % 2, 0);
        assert_eq!(plan.keyint, 300);
    }

    #[test]
    fn mantem_resolucao_quando_sobra_orcamento() {
        let plan = plan_encode(&video(1920, 1080, 60.0, 30.0), 500 * MIB, 1.0, false).unwrap();
        assert_eq!((plan.width, plan.height, plan.fps_cap), (1920, 1080, None));
        assert_eq!(plan.audio_kbps, Some(128));
        assert_eq!(plan.keyint, 600);
    }

    #[test]
    fn usa_degrau_intermediario() {
        // Pouco abaixo do que 1080p30 precisa: cai para 900p, não direto para 720p.
        let info = video(1920, 1080, 30.0, 60.0);
        let needed = BPP_MIN * 1920.0 * 1080.0 * 30.0; // bit/s de vídeo
        let limit = ((needed * 0.9 + 128_000.0) * 60.0 / 8.0 / SAFETY) as u64;
        let plan = plan_encode(&info, limit, 1.0, false).unwrap();
        assert_eq!(plan.height, 900, "{plan:?}");
    }

    #[test]
    fn video_vertical_reduz_a_largura() {
        let plan = plan_encode(&video(1080, 1920, 30.0, 180.0), 10 * MIB, 1.0, false).unwrap();
        assert!(plan.width < 1080 && plan.height > plan.width, "{plan:?}");
    }

    #[test]
    fn longo_demais() {
        let r = plan_encode(&video(1920, 1080, 30.0, 4.0 * 3600.0), 10 * MIB, 1.0, false);
        assert_eq!(r, Err(PlanError::TooLong));
    }
}
