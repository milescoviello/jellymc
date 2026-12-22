use serde::{Deserialize, Serialize};

use crate::preferences::PlaybackPreferences;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct DirectPlayProfile {
    pub container: String,
    #[serde(rename = "Type")]
    pub kind: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub video_codec: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub audio_codec: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct TranscodingProfile {
    pub container: String,
    #[serde(rename = "Type")]
    pub kind: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub video_codec: Option<String>,
    pub audio_codec: String,
    pub protocol: String,
    pub context: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_audio_channels: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min_segments: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub break_on_non_key_frames: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub copy_timestamps: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub enable_subtitles_in_manifest: Option<bool>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct ProfileCondition {
    pub condition: String,
    pub property: String,
    pub value: String,
    pub is_required: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct CodecProfile {
    #[serde(rename = "Type")]
    pub kind: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub codec: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub container: Option<String>,
    pub conditions: Vec<ProfileCondition>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct SubtitleProfile {
    pub format: String,
    pub method: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct DeviceProfile {
    pub name: String,
    pub max_streaming_bitrate: i64,
    pub max_static_bitrate: i64,
    pub music_streaming_transcoding_bitrate: i64,
    pub direct_play_profiles: Vec<DirectPlayProfile>,
    pub transcoding_profiles: Vec<TranscodingProfile>,
    pub container_profiles: Vec<CodecProfile>,
    pub codec_profiles: Vec<CodecProfile>,
    pub subtitle_profiles: Vec<SubtitleProfile>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PlayerKind {
    AvPlayer,
    Mpv,
}

impl PlayerKind {
    pub fn raw(self) -> &'static str {
        match self {
            Self::AvPlayer => "avPlayer",
            Self::Mpv => "mpv",
        }
    }
}

fn condition(condition: &str, property: &str, value: &str) -> ProfileCondition {
    ProfileCondition {
        condition: condition.into(),
        property: property.into(),
        value: value.into(),
        is_required: false,
    }
}

fn codec(kind: &str, codec: Option<&str>, conditions: Vec<ProfileCondition>) -> CodecProfile {
    CodecProfile {
        kind: kind.into(),
        codec: codec.map(str::to_string),
        container: None,
        conditions,
    }
}

fn subtitle(format: &str, method: &str) -> SubtitleProfile {
    SubtitleProfile {
        format: format.into(),
        method: method.into(),
    }
}

fn width_limit(preferences: &PlaybackPreferences) -> Option<CodecProfile> {
    (preferences.max_width > 0).then(|| {
        codec(
            "Video",
            None,
            vec![condition("LessThanEqual", "Width", &preferences.max_width.to_string())],
        )
    })
}

pub fn profile(player: PlayerKind, preferences: &PlaybackPreferences) -> DeviceProfile {
    match player {
        PlayerKind::AvPlayer => av_player(preferences),
        PlayerKind::Mpv => mpv(preferences),
    }
}

pub fn av_player(preferences: &PlaybackPreferences) -> DeviceProfile {
    let mut codecs = vec![
        codec(
            "Video",
            Some("h264"),
            vec![
                condition("LessThanEqual", "VideoBitDepth", "8"),
                condition("LessThanEqual", "VideoLevel", "52"),
                condition("NotEquals", "IsInterlaced", "true"),
            ],
        ),
        codec(
            "Video",
            Some("hevc"),
            vec![
                condition("LessThanEqual", "VideoBitDepth", "10"),
                condition(
                    "EqualsAny",
                    "VideoRangeType",
                    "SDR|HDR10|HDR10Plus|HLG|DOVI|DOVIWithHDR10|DOVIWithHLG|DOVIWithSDR|DOVIWithHDR10Plus",
                ),
                condition("EqualsAny", "VideoCodecTag", "hvc1|dvh1"),
            ],
        ),
        codec(
            "VideoAudio",
            None,
            vec![condition("LessThanEqual", "AudioChannels", "8")],
        ),
    ];
    codecs.extend(width_limit(preferences));

    let mut subtitles: Vec<SubtitleProfile> = ["vtt", "webvtt", "subrip", "srt", "mov_text", "ttml"]
        .iter()
        .map(|format| subtitle(format, "External"))
        .collect();
    let styled = if preferences.keep_ass_styling {
        "Encode"
    } else {
        "External"
    };
    subtitles.extend(["ass", "ssa"].iter().map(|format| subtitle(format, styled)));
    subtitles.extend(
        ["pgssub", "pgs", "dvdsub", "dvbsub", "sub"]
            .iter()
            .map(|format| subtitle(format, "Encode")),
    );

    DeviceProfile {
        name: "jellymc AVPlayer".into(),
        max_streaming_bitrate: preferences.max_bitrate,
        max_static_bitrate: preferences.max_bitrate,
        music_streaming_transcoding_bitrate: 320_000,
        direct_play_profiles: direct_play(
            preferences,
            DirectPlayProfile {
                container: "mp4,m4v,mov".into(),
                kind: "Video".into(),
                video_codec: Some("h264,hevc".into()),
                audio_codec: Some("aac,ac3,eac3,alac,flac,mp3".into()),
            },
        ),
        transcoding_profiles: vec![TranscodingProfile {
            container: "mp4".into(),
            kind: "Video".into(),
            video_codec: Some("hevc,h264".into()),
            audio_codec: "aac,ac3,eac3,flac,alac".into(),
            protocol: "hls".into(),
            context: "Streaming".into(),
            max_audio_channels: Some("8".into()),
            min_segments: Some(2),
            break_on_non_key_frames: Some(true),
            copy_timestamps: None,
            enable_subtitles_in_manifest: Some(false),
        }],
        container_profiles: Vec::new(),
        codec_profiles: codecs,
        subtitle_profiles: subtitles,
    }
}

pub fn mpv(preferences: &PlaybackPreferences) -> DeviceProfile {
    let containers = "mkv,mp4,m4v,mov,webm,ts,m2ts,mts,mpegts,avi,ogg,ogv,flv,wmv,asf,3gp,mpeg,mpg,vob,divx,xvid";
    let subtitles = [
        "ass", "ssa", "subrip", "srt", "vtt", "webvtt", "pgssub", "pgs", "dvdsub", "dvbsub", "sub", "smi", "ttml",
        "mov_text",
    ]
    .iter()
    .flat_map(|format| [subtitle(format, "Embed"), subtitle(format, "External")])
    .collect();
    DeviceProfile {
        name: "jellymc mpv".into(),
        max_streaming_bitrate: preferences.max_bitrate,
        max_static_bitrate: preferences.max_bitrate,
        music_streaming_transcoding_bitrate: 320_000,
        direct_play_profiles: direct_play(
            preferences,
            DirectPlayProfile {
                container: containers.into(),
                kind: "Video".into(),
                video_codec: None,
                audio_codec: None,
            },
        ),
        transcoding_profiles: vec![TranscodingProfile {
            container: "mp4".into(),
            kind: "Video".into(),
            video_codec: Some("hevc,h264".into()),
            audio_codec: "aac,ac3,eac3,opus,flac".into(),
            protocol: "hls".into(),
            context: "Streaming".into(),
            max_audio_channels: Some("8".into()),
            min_segments: Some(2),
            break_on_non_key_frames: Some(true),
            copy_timestamps: None,
            enable_subtitles_in_manifest: None,
        }],
        container_profiles: Vec::new(),
        codec_profiles: width_limit(preferences).into_iter().collect(),
        subtitle_profiles: subtitles,
    }
}

fn direct_play(preferences: &PlaybackPreferences, profile: DirectPlayProfile) -> Vec<DirectPlayProfile> {
    if preferences.force_transcode {
        Vec::new()
    } else {
        vec![profile]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    #[test]
    fn av_player_burns_in_what_it_cannot_draw() {
        let profile = av_player(&PlaybackPreferences::default());
        let mut methods = HashMap::new();
        for subtitle in &profile.subtitle_profiles {
            methods
                .entry(subtitle.format.as_str())
                .or_insert(subtitle.method.as_str());
        }
        assert_eq!(methods["subrip"], "External");
        assert!(
            !profile
                .subtitle_profiles
                .iter()
                .any(|subtitle| subtitle.method == "Hls")
        );
        assert_eq!(
            profile.transcoding_profiles[0].enable_subtitles_in_manifest,
            Some(false)
        );
        assert_eq!(methods["ass"], "Encode");
        assert_eq!(methods["pgssub"], "Encode");
        assert_eq!(profile.direct_play_profiles[0].container, "mp4,m4v,mov");
        assert_eq!(profile.transcoding_profiles[0].protocol, "hls");

        let flattened = PlaybackPreferences {
            keep_ass_styling: false,
            ..Default::default()
        };
        let plain = av_player(&flattened);
        let ass = plain
            .subtitle_profiles
            .iter()
            .find(|subtitle| subtitle.format == "ass")
            .unwrap();
        assert_eq!(ass.method, "External");
    }

    #[test]
    fn mpv_plays_everything_as_it_is() {
        let profile = mpv(&PlaybackPreferences::default());
        let video = profile
            .direct_play_profiles
            .iter()
            .find(|profile| profile.kind == "Video")
            .unwrap();
        assert!(video.container.contains("mkv"));
        assert!(video.video_codec.is_none());
        assert!(
            profile
                .subtitle_profiles
                .iter()
                .any(|subtitle| subtitle.format == "pgssub" && subtitle.method == "Embed")
        );
        assert!(profile.codec_profiles.is_empty());
    }

    #[test]
    fn forcing_a_transcode_offers_no_direct_play() {
        let preferences = PlaybackPreferences {
            force_transcode: true,
            ..Default::default()
        };
        assert!(mpv(&preferences).direct_play_profiles.is_empty());
        assert!(av_player(&preferences).direct_play_profiles.is_empty());
    }

    #[test]
    fn a_width_limit_reaches_both_players() {
        let preferences = PlaybackPreferences {
            max_width: 1920,
            ..Default::default()
        };
        let limit = &mpv(&preferences).codec_profiles[0];
        assert_eq!(limit.conditions[0].property, "Width");
        assert_eq!(limit.conditions[0].value, "1920");
        assert_eq!(av_player(&preferences).codec_profiles.len(), 4);
    }

    #[test]
    fn encodes_as_the_server_spells_it() {
        let json = serde_json::to_string(&av_player(&PlaybackPreferences::default())).unwrap();
        assert!(json.contains(r#""DirectPlayProfiles""#));
        assert!(json.contains(r#""Protocol":"hls""#));
        assert!(json.contains(r#""MaxStreamingBitrate""#));
        assert!(json.contains(r#""ContainerProfiles":[]"#));
        assert!(!json.contains("CopyTimestamps"));
        assert!(!json.contains("null"));
    }
}
