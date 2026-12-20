use serde::{Deserialize, Serialize};
use url::Url;

use crate::json;
use crate::models::{BaseItem, MediaSource, MediaStream, TrickplayInfo};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum PlayMethod {
    #[default]
    DirectPlay,
    DirectStream,
    Transcode,
}

impl PlayMethod {
    pub fn title(self) -> &'static str {
        match self {
            Self::DirectPlay => "Direct Play",
            Self::DirectStream => "Direct Stream",
            Self::Transcode => "Transcode",
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct ExternalSubtitle {
    pub stream_index: i64,
    pub url: Url,
    pub title: String,
    pub language: Option<String>,
    pub codec: Option<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct PlaybackPlan {
    pub item_id: String,
    pub source: MediaSource,
    pub play_session_id: Option<String>,
    pub method: PlayMethod,
    pub url: Url,
    pub start_seconds: f64,
    pub audio_index: Option<i64>,
    pub subtitle_index: Option<i64>,
    pub external_subtitles: Vec<ExternalSubtitle>,
    pub transcode_reasons: Vec<String>,
    pub http_headers: std::collections::HashMap<String, String>,
}

impl PlaybackPlan {
    pub fn audio_streams(&self) -> Vec<MediaStream> {
        self.source.audio_streams()
    }

    pub fn subtitle_streams(&self) -> Vec<MediaStream> {
        self.source.subtitle_streams()
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "PascalCase")]
pub struct PlaybackReport {
    pub item_id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub media_source_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub play_session_id: Option<String>,
    pub position_ticks: i64,
    pub is_paused: bool,
    pub is_muted: bool,
    pub can_seek: bool,
    pub play_method: PlayMethod,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub audio_stream_index: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subtitle_stream_index: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub playback_rate: Option<f64>,
    pub repeat_mode: String,
    pub playback_order: String,
}

impl Default for PlaybackReport {
    fn default() -> Self {
        Self {
            item_id: String::new(),
            media_source_id: None,
            play_session_id: None,
            position_ticks: 0,
            is_paused: false,
            is_muted: false,
            can_seek: true,
            play_method: PlayMethod::DirectPlay,
            audio_stream_index: None,
            subtitle_stream_index: None,
            playback_rate: None,
            repeat_mode: "RepeatNone".into(),
            playback_order: "Default".into(),
        }
    }
}

impl PlaybackReport {
    pub fn new(plan: &PlaybackPlan, position: f64, is_paused: bool) -> Self {
        Self {
            item_id: plan.item_id.clone(),
            media_source_id: Some(plan.source.id.clone()),
            play_session_id: plan.play_session_id.clone(),
            position_ticks: json::from_seconds(position),
            is_paused,
            play_method: plan.method,
            audio_stream_index: plan.audio_index,
            subtitle_stream_index: plan.subtitle_index,
            ..Default::default()
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TrickplayFrame {
    pub tile_index: i64,
    pub x: i64,
    pub y: i64,
    pub width: i64,
    pub height: i64,
}

impl TrickplayFrame {
    pub fn info_for(item: &BaseItem, media_source_id: &str, target_width: i64) -> Option<TrickplayInfo> {
        let trickplay = item.trickplay.as_ref()?;
        let resolutions = trickplay.get(media_source_id).or_else(|| trickplay.values().next())?;
        resolutions
            .values()
            .min_by_key(|info| (info.width - target_width).abs())
            .cloned()
    }

    pub fn new(info: &TrickplayInfo, seconds: f64) -> Option<Self> {
        if info.interval <= 0 || info.tile_width <= 0 || info.tile_height <= 0 || info.thumbnail_count <= 0 {
            return None;
        }
        let thumbnail = ((seconds * 1000.0) as i64 / info.interval)
            .max(0)
            .min(info.thumbnail_count - 1);
        let per_tile = info.tile_width * info.tile_height;
        let in_tile = thumbnail % per_tile;
        Some(Self {
            tile_index: thumbnail / per_tile,
            x: (in_tile % info.tile_width) * info.width,
            y: (in_tile / info.tile_width) * info.height,
            width: info.width,
            height: info.height,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn report_uses_server_ticks_and_pascal_case() {
        let plan = PlaybackPlan {
            item_id: "i".into(),
            source: MediaSource {
                id: "m".into(),
                ..Default::default()
            },
            play_session_id: Some("p".into()),
            method: PlayMethod::DirectPlay,
            url: Url::parse("http://example.com").unwrap(),
            start_seconds: 0.0,
            audio_index: Some(1),
            subtitle_index: None,
            external_subtitles: Vec::new(),
            transcode_reasons: Vec::new(),
            http_headers: Default::default(),
        };
        let report = PlaybackReport::new(&plan, 12.5, true);
        let json = serde_json::to_string(&report).unwrap();
        assert!(json.contains("\"PositionTicks\":125000000"));
        assert!(json.contains("\"PlayMethod\":\"DirectPlay\""));
        assert!(json.contains("\"IsPaused\":true"));
        assert!(!json.contains("positionTicks"));
    }

    #[test]
    fn trickplay_frames_select_tiles_and_cells() {
        let info = TrickplayInfo {
            width: 320,
            height: 180,
            tile_width: 10,
            tile_height: 10,
            thumbnail_count: 250,
            interval: 10_000,
            bandwidth: None,
        };
        assert_eq!(
            TrickplayFrame::new(&info, 0.0),
            Some(TrickplayFrame {
                tile_index: 0,
                x: 0,
                y: 0,
                width: 320,
                height: 180,
            })
        );
        let later = TrickplayFrame::new(&info, 1230.0).unwrap();
        assert_eq!((later.tile_index, later.x, later.y), (1, 960, 360));
        assert_eq!(TrickplayFrame::new(&info, 99_999.0).unwrap().tile_index, 2);
    }
}
