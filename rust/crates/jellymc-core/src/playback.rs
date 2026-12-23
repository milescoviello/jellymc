use serde::{Deserialize, Serialize};
use url::Url;

use crate::client::{ErrorKind, JellyfinClient, JellyfinError};
use crate::json;
use crate::models::{BaseItem, MediaSource, MediaStream, PlaybackInfoResponse, TrickplayInfo};
use crate::profiles::DeviceProfile;

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "PascalCase")]
pub struct PlaybackInfoRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_streaming_bitrate: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub start_time_ticks: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub audio_stream_index: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subtitle_stream_index: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub media_source_id: Option<String>,
    pub device_profile: DeviceProfile,
    pub enable_direct_play: bool,
    pub enable_direct_stream: bool,
    pub enable_transcoding: bool,
    pub allow_video_stream_copy: bool,
    pub allow_audio_stream_copy: bool,
    pub auto_open_live_stream: bool,
    pub always_burn_in_subtitle_when_transcoding: bool,
}

impl PlaybackInfoRequest {
    pub fn new(device_profile: DeviceProfile) -> Self {
        Self {
            user_id: None,
            max_streaming_bitrate: None,
            start_time_ticks: None,
            audio_stream_index: None,
            subtitle_stream_index: None,
            media_source_id: None,
            device_profile,
            enable_direct_play: true,
            enable_direct_stream: true,
            enable_transcoding: true,
            allow_video_stream_copy: true,
            allow_audio_stream_copy: true,
            auto_open_live_stream: true,
            always_burn_in_subtitle_when_transcoding: false,
        }
    }
}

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

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct ExternalSubtitle {
    pub stream_index: i64,
    pub url: Url,
    pub title: String,
    pub language: Option<String>,
    pub codec: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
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

#[derive(Debug, Clone, PartialEq, Default)]
pub struct PlanRequest {
    pub media_source_id: Option<String>,
    pub start_seconds: f64,
    pub audio_index: Option<i64>,
    pub subtitle_index: Option<i64>,
}

impl PlaybackPlan {
    pub fn audio_streams(&self) -> Vec<MediaStream> {
        self.source.audio_streams()
    }

    pub fn subtitle_streams(&self) -> Vec<MediaStream> {
        self.source.subtitle_streams()
    }

    pub fn make(
        item_id: &str,
        response: &PlaybackInfoResponse,
        request: &PlanRequest,
        client: &JellyfinClient,
    ) -> Result<Self, JellyfinError> {
        if let Some(code) = &response.error_code {
            return Err(JellyfinError::new(ErrorKind::Http(403), message_for_error_code(code)));
        }
        let source = response
            .media_sources
            .iter()
            .find(|source| Some(&source.id) == request.media_source_id.as_ref())
            .or_else(|| response.media_sources.first())
            .cloned()
            .ok_or_else(|| JellyfinError::new(ErrorKind::Decoding, "The server offered nothing to play."))?;

        let (method, url, reasons) = if source.supports_direct_play == Some(true) {
            let url = client.direct_stream_url(
                item_id,
                &source.id,
                response.play_session_id.as_deref(),
                source.e_tag.as_deref(),
            );
            (PlayMethod::DirectPlay, url, Vec::new())
        } else if let Some(transcoding) = &source.transcoding_url {
            let method = if source.supports_direct_stream == Some(true) {
                PlayMethod::DirectStream
            } else {
                PlayMethod::Transcode
            };
            (
                method,
                client.authorized_url(transcoding),
                transcode_reasons(transcoding),
            )
        } else {
            return Err(JellyfinError::new(
                ErrorKind::Http(415),
                "The server can neither send this file as it is nor convert it.",
            ));
        };
        let url = url.ok_or_else(|| JellyfinError::new(ErrorKind::BadUrl, "Could not build the stream address."))?;

        let external_subtitles = source
            .subtitle_streams()
            .iter()
            .filter(|stream| stream.delivery_method.as_deref() == Some("External"))
            .filter_map(|stream| {
                let url = client.authorized_url(stream.delivery_url.as_deref()?)?;
                Some(ExternalSubtitle {
                    stream_index: stream.index,
                    url,
                    title: stream.label(),
                    language: stream.language.clone(),
                    codec: stream.codec.clone(),
                })
            })
            .collect();

        let audio_index = request
            .audio_index
            .or(source.default_audio_stream_index)
            .or_else(|| source.audio_streams().first().map(|stream| stream.index));
        let subtitle_index = request
            .subtitle_index
            .or(source.default_subtitle_stream_index.filter(|index| *index >= 0));
        Ok(Self {
            item_id: item_id.to_string(),
            play_session_id: response.play_session_id.clone(),
            method,
            url,
            start_seconds: request.start_seconds,
            audio_index,
            subtitle_index,
            external_subtitles,
            transcode_reasons: reasons,
            http_headers: source.required_http_headers.clone().unwrap_or_default(),
            source,
        })
    }

    pub fn log_summary(&self) -> String {
        let mut parts = vec![self.method.title().to_string()];
        let container = self.source.container.as_deref().unwrap_or("?");
        parts.push(if self.method == PlayMethod::DirectPlay {
            container.to_string()
        } else {
            format!(
                "{container} as {} over {}",
                self.source.transcoding_container.as_deref().unwrap_or("?"),
                self.source.transcoding_sub_protocol.as_deref().unwrap_or("http")
            )
        });
        if let Some(video) = self.source.video_stream() {
            parts.push(format!(
                "video {} {}x{}",
                video.codec.as_deref().unwrap_or("?"),
                video.width.unwrap_or(0),
                video.height.unwrap_or(0)
            ));
        }
        let audio = self
            .audio_index
            .and_then(|index| self.audio_streams().into_iter().find(|stream| stream.index == index));
        if let Some(audio) = audio {
            parts.push(format!(
                "audio #{} {} {}",
                audio.index,
                audio.codec.as_deref().unwrap_or("?"),
                audio.language.as_deref().unwrap_or("und")
            ));
        }
        let subtitle = self
            .subtitle_index
            .and_then(|index| self.subtitle_streams().into_iter().find(|stream| stream.index == index));
        match subtitle {
            Some(subtitle) => {
                let drawn = self
                    .external_subtitles
                    .iter()
                    .any(|external| external.stream_index == subtitle.index);
                let delivery = if drawn {
                    "drawn by the app".to_string()
                } else {
                    subtitle.delivery_method.clone().unwrap_or_else(|| "?".into())
                };
                parts.push(format!(
                    "subtitle #{} {} {} {delivery}",
                    subtitle.index,
                    subtitle.codec.as_deref().unwrap_or("?"),
                    subtitle.language.as_deref().unwrap_or("und")
                ));
            }
            None => parts.push("no subtitle".into()),
        }
        parts.push(format!("from {}", json::clock(self.start_seconds)));
        if !self.transcode_reasons.is_empty() {
            parts.push(format!("because {}", self.reason_summary()));
        }
        parts.join(", ")
    }

    pub fn video_is_copied(&self) -> bool {
        if self.method != PlayMethod::Transcode {
            return true;
        }
        let encodes = [
            "RefFramesNotSupported",
            "AnamorphicVideoNotSupported",
            "InterlacedVideoNotSupported",
            "UnknownVideoStreamInfo",
        ];
        !self.transcode_reasons.iter().any(|reason| {
            reason.starts_with("Video") || reason.starts_with("Subtitle") || encodes.contains(&reason.as_str())
        })
    }

    pub fn method_title(&self) -> &'static str {
        if self.method == PlayMethod::Transcode && self.video_is_copied() {
            "Remux"
        } else {
            self.method.title()
        }
    }

    pub fn reason_summary(&self) -> String {
        self.transcode_reasons
            .iter()
            .map(|reason| {
                let mut words = String::new();
                for character in reason.replace("NotSupported", "").chars() {
                    if character.is_uppercase() && !words.is_empty() {
                        words.push(' ');
                    }
                    words.push(character);
                }
                words.to_lowercase()
            })
            .collect::<Vec<_>>()
            .join(", ")
    }
}

pub fn transcode_reasons(url: &str) -> Vec<String> {
    let Some((_, query)) = url.split_once('?') else {
        return Vec::new();
    };
    let query = query.split('#').next().unwrap_or_default();
    url::form_urlencoded::parse(query.as_bytes())
        .find(|(name, _)| name.eq_ignore_ascii_case("transcodereasons"))
        .map(|(_, value)| {
            value
                .split(',')
                .filter(|reason| !reason.is_empty())
                .map(str::to_string)
                .collect()
        })
        .unwrap_or_default()
}

pub fn message_for_error_code(code: &str) -> String {
    match code {
        "NotAllowed" => "This account is not allowed to play this.".into(),
        "NoCompatibleStream" => "The server found no way to play this on this device.".into(),
        "RateLimitExceeded" => "The server is limiting how much can stream at once.".into(),
        _ => format!("The server refused to play this ({code})."),
    }
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "PascalCase")]
pub struct TrickplayPreview {
    pub tile: Url,
    pub frame: TrickplayFrame,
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

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "PascalCase")]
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

    use crate::client::DeviceIdentity;
    use crate::models::MediaStreamKind;

    fn client() -> JellyfinClient {
        JellyfinClient::new(
            "http://jelly.lan:8096",
            DeviceIdentity::new("Test", "device-1", "0.1.0"),
        )
        .signed_in("secret-token", "user-1")
    }

    fn stream(kind: MediaStreamKind, index: i64, codec: &str) -> MediaStream {
        MediaStream {
            kind,
            index,
            codec: Some(codec.into()),
            ..Default::default()
        }
    }

    fn external(index: i64, codec: &str, url: &str) -> MediaStream {
        MediaStream {
            delivery_method: Some("External".into()),
            delivery_url: Some(url.into()),
            ..stream(MediaStreamKind::Subtitle, index, codec)
        }
    }

    fn response(source: MediaSource, play_session_id: Option<&str>) -> PlaybackInfoResponse {
        PlaybackInfoResponse {
            media_sources: vec![source],
            play_session_id: play_session_id.map(str::to_string),
            error_code: None,
        }
    }

    fn request(start: f64, audio: Option<i64>, subtitle: Option<i64>) -> PlanRequest {
        PlanRequest {
            media_source_id: None,
            start_seconds: start,
            audio_index: audio,
            subtitle_index: subtitle,
        }
    }

    #[test]
    fn direct_play_opens_the_static_file_with_its_key() {
        let source = MediaSource {
            id: "ms1".into(),
            supports_direct_play: Some(true),
            e_tag: Some("etag".into()),
            media_streams: Some(vec![
                stream(MediaStreamKind::Video, 0, "h264"),
                MediaStream {
                    language: Some("eng".into()),
                    ..stream(MediaStreamKind::Audio, 1, "aac")
                },
            ]),
            ..Default::default()
        };
        let plan = PlaybackPlan::make(
            "item",
            &response(source, Some("ps")),
            &request(42.0, None, None),
            &client(),
        )
        .unwrap();
        assert_eq!(plan.method, PlayMethod::DirectPlay);
        let url = plan.url.as_str();
        assert!(url.starts_with("http://jelly.lan:8096/Videos/item/stream?"));
        assert!(url.contains("static=true"));
        assert!(url.contains("mediaSourceId=ms1"));
        assert!(url.contains("playSessionId=ps"));
        assert!(url.contains("ApiKey=secret-token"));
        assert_eq!(plan.audio_index, Some(1));
        assert_eq!(plan.subtitle_index, None);
    }

    #[test]
    fn a_transcode_uses_the_servers_url_and_says_why() {
        let source = MediaSource {
            id: "ms1".into(),
            supports_direct_play: Some(false),
            supports_direct_stream: Some(false),
            transcoding_url: Some("/videos/item/master.m3u8?DeviceId=d&MediaSourceId=ms1&TranscodeReasons=VideoCodecNotSupported,SubtitleCodecNotSupported".into()),
            media_streams: Some(vec![
                stream(MediaStreamKind::Video, 0, "hevc"),
                stream(MediaStreamKind::Audio, 1, "opus"),
                MediaStream {
                    is_external: Some(true),
                    ..external(2, "subrip", "/Videos/item/ms1/Subtitles/2/0/Stream.srt")
                },
            ]),
            ..Default::default()
        };
        let plan = PlaybackPlan::make(
            "item",
            &response(source, Some("ps")),
            &request(0.0, Some(1), Some(2)),
            &client(),
        )
        .unwrap();
        assert_eq!(plan.method, PlayMethod::Transcode);
        assert!(plan.url.as_str().contains("master.m3u8"));
        assert!(plan.url.as_str().contains("ApiKey=secret-token"));
        assert_eq!(
            plan.transcode_reasons,
            ["VideoCodecNotSupported", "SubtitleCodecNotSupported"]
        );
        assert_eq!(plan.reason_summary(), "video codec, subtitle codec");
        assert!(!plan.video_is_copied());
        assert_eq!(plan.method_title(), "Transcode");
        let indexes: Vec<i64> = plan
            .external_subtitles
            .iter()
            .map(|subtitle| subtitle.stream_index)
            .collect();
        assert_eq!(indexes, [2]);
        assert!(plan.external_subtitles[0].url.as_str().contains("ApiKey=secret-token"));
    }

    #[test]
    fn the_log_says_how_it_plays_and_where_the_subtitle_comes_from() {
        let source = MediaSource {
            id: "ms1".into(),
            container: Some("mkv".into()),
            supports_direct_play: Some(false),
            supports_direct_stream: Some(true),
            transcoding_url: Some(
                "/videos/item/master.m3u8?MediaSourceId=ms1&TranscodeReasons=ContainerNotSupported".into(),
            ),
            transcoding_container: Some("mp4".into()),
            transcoding_sub_protocol: Some("hls".into()),
            media_streams: Some(vec![
                MediaStream {
                    width: Some(1920),
                    height: Some(1080),
                    ..stream(MediaStreamKind::Video, 0, "hevc")
                },
                MediaStream {
                    language: Some("jpn".into()),
                    ..stream(MediaStreamKind::Audio, 1, "aac")
                },
                MediaStream {
                    language: Some("eng".into()),
                    ..external(2, "subrip", "/Videos/item/ms1/Subtitles/2/0/Stream.srt")
                },
            ]),
            ..Default::default()
        };
        let plan = PlaybackPlan::make(
            "item",
            &response(source, Some("ps")),
            &request(323.0, Some(1), Some(2)),
            &client(),
        )
        .unwrap();
        assert_eq!(
            plan.log_summary(),
            "Direct Stream, mkv as mp4 over hls, video hevc 1920x1080, audio #1 aac jpn, subtitle #2 subrip eng drawn by the app, from 5:23, because container"
        );
    }

    #[test]
    fn a_remux_is_direct_stream() {
        let source = MediaSource {
            id: "ms1".into(),
            supports_direct_play: Some(false),
            supports_direct_stream: Some(true),
            transcoding_url: Some("/videos/item/master.m3u8?MediaSourceId=ms1".into()),
            ..Default::default()
        };
        let plan = PlaybackPlan::make("item", &response(source, None), &request(0.0, None, None), &client()).unwrap();
        assert_eq!(plan.method, PlayMethod::DirectStream);
        assert!(plan.video_is_copied());
    }

    #[test]
    fn a_container_only_transcode_is_a_remux() {
        let source = MediaSource {
            id: "ms1".into(),
            supports_direct_play: Some(false),
            transcoding_url: Some(
                "/videos/item/master.m3u8?TranscodeReasons=ContainerNotSupported%2CAudioCodecNotSupported".into(),
            ),
            ..Default::default()
        };
        let plan = PlaybackPlan::make("item", &response(source, None), &request(0.0, None, None), &client()).unwrap();
        assert_eq!(
            plan.transcode_reasons,
            ["ContainerNotSupported", "AudioCodecNotSupported"]
        );
        assert_eq!(plan.method_title(), "Remux");
    }

    #[test]
    fn a_refusal_is_an_error() {
        let refused = PlaybackInfoResponse {
            media_sources: Vec::new(),
            play_session_id: None,
            error_code: Some("NotAllowed".into()),
        };
        let error = PlaybackPlan::make("item", &refused, &request(0.0, None, None), &client()).unwrap_err();
        assert_eq!(error.message, "This account is not allowed to play this.");
        let empty = PlaybackInfoResponse::default();
        assert!(PlaybackPlan::make("item", &empty, &request(0.0, None, None), &client()).is_err());
        let neither = response(
            MediaSource {
                id: "ms1".into(),
                ..Default::default()
            },
            None,
        );
        let error = PlaybackPlan::make("item", &neither, &request(0.0, None, None), &client()).unwrap_err();
        assert_eq!(error.kind, ErrorKind::Http(415));
    }

    #[test]
    fn the_request_names_the_source_and_omits_what_is_unset() {
        let mut body = PlaybackInfoRequest::new(crate::profiles::mpv(&Default::default()));
        body.media_source_id = Some("ms1".into());
        body.subtitle_stream_index = Some(-1);
        let json = serde_json::to_value(&body).unwrap();
        assert_eq!(json["MediaSourceId"], "ms1");
        assert_eq!(json["SubtitleStreamIndex"], -1);
        assert_eq!(json["EnableDirectPlay"], true);
        assert_eq!(json["AlwaysBurnInSubtitleWhenTranscoding"], false);
        assert!(json.get("AudioStreamIndex").is_none());
        assert_eq!(json["DeviceProfile"]["Name"], "jellymc mpv");
    }
}
