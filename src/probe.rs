//! Lê as informações de um vídeo com o ffprobe.

use crate::tools::{Tools, hidden_command};
use serde::Deserialize;
use std::fmt;
use std::path::Path;

/// O que o programa precisa saber de um vídeo.
#[derive(Debug, Clone, PartialEq)]
pub struct VideoInfo {
    pub duration_s: f64,
    /// Largura de exibição (já com a rotação aplicada).
    pub width: u32,
    /// Altura de exibição (já com a rotação aplicada).
    pub height: u32,
    pub fps: f64,
    pub has_audio: bool,
    /// Faixas de áudio a usar, pela posição entre as faixas de áudio
    /// (`0:a:N`). O NVIDIA App pode gravar o microfone numa faixa separada.
    pub audio_tracks: Vec<usize>,
    pub hdr: bool,
    /// Índice do stream de vídeo real (ignora capas embutidas).
    pub video_index: usize,
    pub size_bytes: u64,
}

#[derive(Debug, Clone, PartialEq)]
pub enum ProbeError {
    NotAVideo,
    Failed(String),
}

impl fmt::Display for ProbeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ProbeError::NotAVideo => write!(f, "não é um vídeo"),
            ProbeError::Failed(d) => write!(f, "não consegui ler o vídeo: {d}"),
        }
    }
}

impl std::error::Error for ProbeError {}

#[derive(Deserialize, Default)]
struct Doc {
    #[serde(default)]
    streams: Vec<Stream>,
    #[serde(default)]
    format: Format,
}

#[derive(Deserialize, Default)]
struct Format {
    duration: Option<String>,
}

#[derive(Deserialize, Default)]
struct Stream {
    #[serde(default)]
    index: usize,
    #[serde(default)]
    codec_type: String,
    codec_name: Option<String>,
    #[serde(default)]
    width: u32,
    #[serde(default)]
    height: u32,
    avg_frame_rate: Option<String>,
    r_frame_rate: Option<String>,
    duration: Option<String>,
    color_transfer: Option<String>,
    #[serde(default)]
    disposition: Disposition,
    #[serde(default)]
    side_data_list: Vec<SideData>,
    #[serde(default)]
    tags: Tags,
}

#[derive(Deserialize, Default)]
struct Disposition {
    #[serde(default)]
    attached_pic: u8,
}

#[derive(Deserialize, Default)]
struct SideData {
    rotation: Option<f64>,
}

#[derive(Deserialize, Default)]
struct Tags {
    rotate: Option<String>,
    language: Option<String>,
}

fn parse_rate(rate: Option<&str>) -> Option<f64> {
    let (num, den) = rate?.split_once('/')?;
    let num: f64 = num.trim().parse().ok()?;
    let den: f64 = den.trim().parse().ok()?;
    if den == 0.0 {
        return None;
    }
    let fps = num / den;
    (fps > 0.0 && fps <= 240.0).then_some(fps)
}

fn parse_duration(d: Option<&str>) -> Option<f64> {
    d?.trim().parse::<f64>().ok().filter(|d| *d > 0.0)
}

/// Interpreta a saída JSON do ffprobe (`-show_format -show_streams`).
pub fn parse_ffprobe_json(json: &str, size_bytes: u64) -> Result<VideoInfo, ProbeError> {
    let doc: Doc = serde_json::from_str(json)
        .map_err(|e| ProbeError::Failed(format!("JSON inválido: {e}")))?;
    let video = doc
        .streams
        .iter()
        .find(|s| s.codec_type == "video" && s.disposition.attached_pic != 1)
        .ok_or(ProbeError::NotAVideo)?;
    let duration_s = parse_duration(doc.format.duration.as_deref())
        .or_else(|| parse_duration(video.duration.as_deref()))
        .ok_or(ProbeError::NotAVideo)?;
    let fps = parse_rate(video.avg_frame_rate.as_deref())
        .or_else(|| parse_rate(video.r_frame_rate.as_deref()))
        .unwrap_or(30.0);
    let rotation = video
        .side_data_list
        .iter()
        .find_map(|sd| sd.rotation)
        .or_else(|| {
            video
                .tags
                .rotate
                .as_deref()
                .and_then(|r| r.trim().parse().ok())
        })
        .unwrap_or(0.0);
    let quarter_turn = (rotation.round() as i64).rem_euclid(180) == 90;
    let (width, height) = if quarter_turn {
        (video.height, video.width)
    } else {
        (video.width, video.height)
    };
    if width == 0 || height == 0 {
        return Err(ProbeError::NotAVideo);
    }
    let hdr = matches!(
        video.color_transfer.as_deref(),
        Some("smpte2084") | Some("arib-std-b67")
    );
    let audio: Vec<&Stream> = doc
        .streams
        .iter()
        .filter(|s| s.codec_type == "audio")
        .collect();
    let audio_tracks = choose_audio_tracks(&audio);
    Ok(VideoInfo {
        duration_s,
        width,
        height,
        fps,
        has_audio: !audio_tracks.is_empty(),
        audio_tracks,
        hdr,
        video_index: video.index,
        size_bytes,
    })
}

/// Codecs de áudio que qualquer build do FFmpeg decodifica. Uma faixa fora
/// desta lista (por exemplo, a APAC do Áudio Espacial do iPhone) derrubaria a
/// mistura inteira.
fn is_common_audio_codec(codec: &str) -> bool {
    matches!(
        codec,
        "aac"
            | "mp3"
            | "mp2"
            | "opus"
            | "vorbis"
            | "flac"
            | "alac"
            | "ac3"
            | "eac3"
            | "dts"
            | "truehd"
            | "wmav1"
            | "wmav2"
            | "amr_nb"
            | "amr_wb"
    ) || codec.starts_with("pcm_")
}

/// Escolhe as faixas de áudio a misturar (posições entre as faixas de
/// áudio). Faixas de idiomas diferentes são dublagens: aí fica só a primeira.
fn choose_audio_tracks(audio: &[&Stream]) -> Vec<usize> {
    let usable: Vec<usize> = audio
        .iter()
        .enumerate()
        .filter(|(_, s)| s.codec_name.as_deref().is_some_and(is_common_audio_codec))
        .map(|(i, _)| i)
        .collect();
    let Some(&first) = usable.first() else {
        // Nenhuma faixa conhecida: tenta a primeira, como antes.
        return if audio.is_empty() {
            Vec::new()
        } else {
            vec![0]
        };
    };
    let mut languages: Vec<&str> = usable
        .iter()
        .filter_map(|&i| audio[i].tags.language.as_deref())
        .filter(|l| !l.is_empty() && *l != "und")
        .collect();
    languages.sort_unstable();
    languages.dedup();
    if languages.len() > 1 {
        return vec![first];
    }
    usable
}

/// Roda o ffprobe no arquivo e interpreta o resultado.
pub fn probe(tools: &Tools, path: &Path) -> Result<VideoInfo, ProbeError> {
    let size_bytes = std::fs::metadata(path)
        .map_err(|e| ProbeError::Failed(e.to_string()))?
        .len();
    let out = hidden_command(&tools.ffprobe)
        .args([
            "-v",
            "error",
            "-print_format",
            "json",
            "-show_format",
            "-show_streams",
        ])
        .arg(path)
        .output()
        .map_err(|e| ProbeError::Failed(e.to_string()))?;
    if !out.status.success() {
        return Err(ProbeError::NotAVideo);
    }
    parse_ffprobe_json(&String::from_utf8_lossy(&out.stdout), size_bytes)
}
