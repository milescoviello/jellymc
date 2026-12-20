use std::collections::{BTreeMap, HashSet};
use std::fs;
use std::io;
use std::path::Path;

use serde::{Deserialize, Deserializer, Serialize};

use crate::models::{BaseItem, MediaSegmentKind, MediaSource, MediaStream};
use crate::paths::write_atomic;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct PlaybackPreferences {
    pub max_bitrate: i64,
    pub max_width: i64,
    #[serde(rename = "keepASSStyling")]
    pub keep_ass_styling: bool,
    pub force_transcode: bool,
}

impl Default for PlaybackPreferences {
    fn default() -> Self {
        Self {
            max_bitrate: 120_000_000,
            max_width: 0,
            keep_ass_styling: true,
            force_transcode: false,
        }
    }
}

impl PlaybackPreferences {
    pub const BITRATE_CHOICES: &[(&str, i64)] = &[
        ("Original", 120_000_000),
        ("40 Mbps", 40_000_000),
        ("20 Mbps", 20_000_000),
        ("10 Mbps", 10_000_000),
        ("6 Mbps", 6_000_000),
        ("3 Mbps", 3_000_000),
        ("1.5 Mbps", 1_500_000),
    ];
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum SegmentAction {
    Ask,
    Skip,
    Ignore,
}

impl SegmentAction {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Ask => "ask",
            Self::Skip => "skip",
            Self::Ignore => "ignore",
        }
    }

    pub fn from_name(raw: &str) -> Option<Self> {
        match raw {
            "ask" => Some(Self::Ask),
            "skip" => Some(Self::Skip),
            "ignore" => Some(Self::Ignore),
            _ => None,
        }
    }

    pub fn title(self) -> &'static str {
        match self {
            Self::Ask => "Show Skip Button",
            Self::Skip => "Skip Automatically",
            Self::Ignore => "Do Nothing",
        }
    }
}

pub fn default_segment_action(kind: MediaSegmentKind) -> SegmentAction {
    match kind {
        MediaSegmentKind::Commercial => SegmentAction::Skip,
        MediaSegmentKind::Unknown => SegmentAction::Ignore,
        _ => SegmentAction::Ask,
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum SubtitleSize {
    Small,
    #[default]
    Normal,
    Large,
    Huge,
}

impl SubtitleSize {
    pub fn title(self) -> &'static str {
        match self {
            Self::Small => "Small",
            Self::Normal => "Normal",
            Self::Large => "Large",
            Self::Huge => "Huge",
        }
    }

    pub fn scale(self) -> f64 {
        match self {
            Self::Small => 0.8,
            Self::Normal => 1.0,
            Self::Large => 1.25,
            Self::Huge => 1.6,
        }
    }
}

impl<'de> Deserialize<'de> for SubtitleSize {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let value = String::deserialize(deserializer)?;
        Ok(match value.as_str() {
            "small" => Self::Small,
            "normal" => Self::Normal,
            "large" => Self::Large,
            "huge" => Self::Huge,
            _ => Self::Normal,
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum SubtitleMode {
    #[default]
    Smart,
    Always,
    #[serde(rename = "forcedOnly")]
    ForcedOnly,
    Never,
}

impl SubtitleMode {
    pub fn title(self) -> &'static str {
        match self {
            Self::Smart => "When audio is another language",
            Self::Always => "Always",
            Self::ForcedOnly => "Forced only",
            Self::Never => "Never",
        }
    }
}

impl<'de> Deserialize<'de> for SubtitleMode {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let value = String::deserialize(deserializer)?;
        Ok(match value.as_str() {
            "smart" => Self::Smart,
            "always" => Self::Always,
            "forcedOnly" => Self::ForcedOnly,
            "never" => Self::Never,
            _ => Self::Smart,
        })
    }
}

mod segment_actions {
    use std::collections::BTreeMap;

    use serde::ser::SerializeSeq;
    use serde::{Deserialize, Deserializer, Serializer};

    use super::SegmentAction;
    use crate::models::MediaSegmentKind;

    pub fn serialize<S>(value: &BTreeMap<MediaSegmentKind, SegmentAction>, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        let mut sequence = serializer.serialize_seq(Some(value.len() * 2))?;
        for (kind, action) in value {
            sequence.serialize_element(kind.as_str())?;
            sequence.serialize_element(action.as_str())?;
        }
        sequence.end()
    }

    pub fn deserialize<'de, D>(deserializer: D) -> Result<BTreeMap<MediaSegmentKind, SegmentAction>, D::Error>
    where
        D: Deserializer<'de>,
    {
        let values = Option::<Vec<String>>::deserialize(deserializer)?.unwrap_or_default();
        if values.len() % 2 != 0 {
            return Err(serde::de::Error::custom("segment actions must be key/value pairs"));
        }
        let mut result = BTreeMap::new();
        for pair in values.as_chunks::<2>().0 {
            let action = SegmentAction::from_name(&pair[1])
                .ok_or_else(|| serde::de::Error::custom(format!("unknown segment action: {}", pair[1])))?;
            result.insert(MediaSegmentKind::from_name(&pair[0]), action);
        }
        Ok(result)
    }
}

fn lenient_subtitle_mode<'de, D>(deserializer: D) -> Result<SubtitleMode, D::Error>
where
    D: Deserializer<'de>,
{
    let value = serde_json::Value::deserialize(deserializer)?;
    Ok(match value.as_str() {
        Some("smart") => SubtitleMode::Smart,
        Some("always") => SubtitleMode::Always,
        Some("forcedOnly") => SubtitleMode::ForcedOnly,
        Some("never") => SubtitleMode::Never,
        _ => SubtitleMode::Smart,
    })
}

fn lenient_subtitle_size<'de, D>(deserializer: D) -> Result<SubtitleSize, D::Error>
where
    D: Deserializer<'de>,
{
    let value = serde_json::Value::deserialize(deserializer)?;
    Ok(match value.as_str() {
        Some("small") => SubtitleSize::Small,
        Some("normal") => SubtitleSize::Normal,
        Some("large") => SubtitleSize::Large,
        Some("huge") => SubtitleSize::Huge,
        _ => SubtitleSize::Normal,
    })
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Preferences {
    pub local_playback: PlaybackPreferences,
    pub remote_playback: PlaybackPreferences,
    #[serde(default, with = "segment_actions")]
    pub segment_actions: BTreeMap<MediaSegmentKind, SegmentAction>,
    pub autoplay_next: bool,
    pub preferred_audio_language: Option<String>,
    pub preferred_subtitle_language: Option<String>,
    #[serde(default, deserialize_with = "lenient_subtitle_mode")]
    pub subtitle_mode: SubtitleMode,
    #[serde(default, deserialize_with = "lenient_subtitle_size")]
    pub subtitle_size: SubtitleSize,
}

impl Default for Preferences {
    fn default() -> Self {
        Self {
            local_playback: PlaybackPreferences::default(),
            remote_playback: PlaybackPreferences {
                max_bitrate: 10_000_000,
                ..Default::default()
            },
            segment_actions: BTreeMap::new(),
            autoplay_next: true,
            preferred_audio_language: None,
            preferred_subtitle_language: None,
            subtitle_mode: SubtitleMode::Smart,
            subtitle_size: SubtitleSize::Normal,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "PascalCase")]
pub struct Shared {
    #[serde(default, with = "segment_actions")]
    pub segment_actions: BTreeMap<MediaSegmentKind, SegmentAction>,
    pub autoplay_next: bool,
    pub preferred_audio_language: Option<String>,
    pub preferred_subtitle_language: Option<String>,
    pub subtitle_mode: SubtitleMode,
    pub subtitle_size: SubtitleSize,
}

impl Default for Shared {
    fn default() -> Self {
        let preferences = Preferences::default();
        Self {
            segment_actions: preferences.segment_actions,
            autoplay_next: preferences.autoplay_next,
            preferred_audio_language: preferences.preferred_audio_language,
            preferred_subtitle_language: preferences.preferred_subtitle_language,
            subtitle_mode: preferences.subtitle_mode,
            subtitle_size: preferences.subtitle_size,
        }
    }
}

impl Preferences {
    pub fn shared(&self) -> Shared {
        Shared {
            segment_actions: self.segment_actions.clone(),
            autoplay_next: self.autoplay_next,
            preferred_audio_language: self.preferred_audio_language.clone(),
            preferred_subtitle_language: self.preferred_subtitle_language.clone(),
            subtitle_mode: self.subtitle_mode,
            subtitle_size: self.subtitle_size,
        }
    }

    pub fn set_shared(&mut self, shared: Shared) {
        self.segment_actions = shared.segment_actions;
        self.autoplay_next = shared.autoplay_next;
        self.preferred_audio_language = shared.preferred_audio_language;
        self.preferred_subtitle_language = shared.preferred_subtitle_language;
        self.subtitle_mode = shared.subtitle_mode;
        self.subtitle_size = shared.subtitle_size;
    }

    pub fn action_for(&self, kind: MediaSegmentKind) -> SegmentAction {
        self.segment_actions
            .get(&kind)
            .copied()
            .unwrap_or_else(|| default_segment_action(kind))
    }

    pub fn load(path: &Path) -> Self {
        Self::load_with_legacy(path, None)
    }

    pub fn load_with_legacy(path: &Path, legacy: Option<&[u8]>) -> Self {
        fs::read(path)
            .ok()
            .and_then(|data| serde_json::from_slice(&data).ok())
            .or_else(|| legacy.and_then(|data| serde_json::from_slice(data).ok()))
            .unwrap_or_default()
    }

    pub fn save(&self, path: &Path) -> io::Result<()> {
        let data = serde_json::to_vec(self).map_err(io::Error::other)?;
        write_atomic(path, &data)
    }

    pub fn initial_tracks(&self, source: &MediaSource, item: Option<&BaseItem>) -> (Option<i64>, Option<i64>) {
        let audio_streams = source.audio_streams();
        let flagged = audio_streams
            .iter()
            .find(|stream| Some(stream.index) == source.default_audio_stream_index)
            .or_else(|| audio_streams.iter().find(|stream| stream.is_default == Some(true)))
            .cloned();
        let original = if self.preferred_audio_language.is_none() {
            item.map(Self::original_languages).unwrap_or_default()
        } else {
            HashSet::new()
        };
        let audio = audio_streams
            .iter()
            .find(|stream| stream.language == self.preferred_audio_language)
            .cloned()
            .or_else(|| {
                flagged.as_ref().and_then(|stream| {
                    original
                        .contains(stream.language.as_deref().unwrap_or(""))
                        .then(|| stream.clone())
                })
            })
            .or_else(|| {
                audio_streams
                    .iter()
                    .find(|stream| original.contains(stream.language.as_deref().unwrap_or("")))
                    .cloned()
            })
            .or_else(|| flagged.clone())
            .or_else(|| audio_streams.first().cloned());
        let follows_file = flagged.is_none()
            || audio.as_ref().map(|stream| stream.index) == flagged.as_ref().map(|stream| stream.index);
        let subtitles = source.subtitle_streams();
        let wanted = self.preferred_subtitle_language.clone();
        let subtitle = match self.subtitle_mode {
            SubtitleMode::Never => None,
            SubtitleMode::ForcedOnly => subtitles
                .iter()
                .find(|stream| {
                    stream.is_forced == Some(true)
                        && (stream.language == audio.as_ref().and_then(|audio| audio.language.clone())
                            || wanted.is_none()
                            || stream.language == wanted)
                })
                .cloned(),
            SubtitleMode::Always => subtitles
                .iter()
                .find(|stream| stream.language == wanted && stream.is_forced != Some(true))
                .or_else(|| {
                    subtitles
                        .iter()
                        .find(|stream| Some(stream.index) == source.default_subtitle_stream_index)
                })
                .or_else(|| subtitles.first())
                .cloned(),
            SubtitleMode::Smart => {
                if let (Some(wanted_language), Some(audio_language)) =
                    (&wanted, audio.as_ref().and_then(|audio| audio.language.clone()))
                {
                    if audio_language.as_str() != wanted_language.as_str() && audio_language != "und" {
                        subtitles
                            .iter()
                            .find(|stream| {
                                stream.language.as_ref() == Some(wanted_language) && stream.is_forced != Some(true)
                            })
                            .or_else(|| {
                                subtitles
                                    .iter()
                                    .find(|stream| stream.language.as_ref() == Some(wanted_language))
                            })
                            .cloned()
                    } else {
                        smart_file_subtitles(&subtitles, source, audio.as_ref(), &wanted, follows_file)
                    }
                } else {
                    smart_file_subtitles(&subtitles, source, audio.as_ref(), &wanted, follows_file)
                }
            }
        };
        (audio.map(|stream| stream.index), subtitle.map(|stream| stream.index))
    }

    pub fn original_languages(item: &BaseItem) -> HashSet<String> {
        let Some(country) = item
            .production_locations
            .as_ref()
            .and_then(|locations| locations.first())
            .map(|location| location.to_lowercase())
        else {
            return HashSet::new();
        };
        let languages: &[(&[&str], &[&str])] = &[
            (
                &[
                    "united states of america",
                    "united states",
                    "usa",
                    "united kingdom",
                    "uk",
                    "canada",
                    "australia",
                    "new zealand",
                    "ireland",
                ],
                &["eng"],
            ),
            (&["japan"], &["jpn"]),
            (&["south korea", "korea", "republic of korea"], &["kor"]),
            (&["china", "hong kong", "taiwan"], &["chi", "zho"]),
            (&["france"], &["fre", "fra"]),
            (&["germany"], &["ger", "deu"]),
            (&["spain", "mexico", "argentina"], &["spa"]),
            (&["italy"], &["ita"]),
            (&["russia", "russian federation"], &["rus"]),
            (&["brazil", "portugal"], &["por"]),
            (&["sweden"], &["swe"]),
            (&["denmark"], &["dan"]),
            (&["norway"], &["nor", "nob"]),
            (&["netherlands"], &["dut", "nld"]),
            (&["poland"], &["pol"]),
            (&["turkey"], &["tur"]),
            (&["thailand"], &["tha"]),
        ];
        languages
            .iter()
            .find(|(countries, _)| countries.contains(&country.as_str()))
            .map(|(_, codes)| codes.iter().map(|code| (*code).to_string()).collect())
            .unwrap_or_default()
    }
}

fn smart_file_subtitles(
    subtitles: &[MediaStream],
    source: &MediaSource,
    audio: Option<&MediaStream>,
    wanted: &Option<String>,
    follows_file: bool,
) -> Option<MediaStream> {
    subtitles
        .iter()
        .find(|stream| {
            stream.is_forced == Some(true)
                && (stream.language == audio.and_then(|audio| audio.language.clone()) || stream.language == *wanted)
        })
        .or_else(|| {
            follows_file
                .then(|| {
                    subtitles.iter().find(|stream| {
                        Some(stream.index) == source.default_subtitle_stream_index && stream.is_default == Some(true)
                    })
                })
                .flatten()
        })
        .cloned()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NetworkKind {
    Wifi,
    Cellular,
    Offline,
}

#[cfg(test)]
mod tests {
    use super::*;

    fn stream(kind: crate::models::MediaStreamKind, index: i64, language: Option<&str>, forced: bool) -> MediaStream {
        MediaStream {
            kind,
            index,
            language: language.map(str::to_string),
            is_forced: Some(forced),
            ..Default::default()
        }
    }

    fn source() -> MediaSource {
        MediaSource {
            id: "m".into(),
            media_streams: Some(vec![
                stream(crate::models::MediaStreamKind::Video, 0, None, false),
                stream(crate::models::MediaStreamKind::Audio, 1, Some("jpn"), false),
                stream(crate::models::MediaStreamKind::Audio, 2, Some("eng"), false),
                stream(crate::models::MediaStreamKind::Subtitle, 3, Some("eng"), true),
                stream(crate::models::MediaStreamKind::Subtitle, 4, Some("eng"), false),
            ]),
            ..Default::default()
        }
    }

    fn dubbed_film() -> (MediaSource, BaseItem) {
        let mut source = MediaSource {
            id: "m".into(),
            default_audio_stream_index: Some(1),
            default_subtitle_stream_index: Some(3),
            ..Default::default()
        };
        source.media_streams = Some(vec![
            stream(crate::models::MediaStreamKind::Video, 0, Some("und"), false),
            MediaStream {
                is_default: Some(true),
                ..stream(crate::models::MediaStreamKind::Audio, 1, Some("rus"), false)
            },
            stream(crate::models::MediaStreamKind::Audio, 2, Some("eng"), false),
            MediaStream {
                is_default: Some(true),
                ..stream(crate::models::MediaStreamKind::Subtitle, 3, Some("rus"), false)
            },
            stream(crate::models::MediaStreamKind::Subtitle, 4, Some("eng"), false),
        ]);
        let item = BaseItem {
            id: "film".into(),
            production_locations: Some(vec!["United States of America".into()]),
            ..Default::default()
        };
        (source, item)
    }

    #[test]
    fn smart_subtitles_follow_audio() {
        let mut preferences = Preferences {
            preferred_subtitle_language: Some("eng".into()),
            preferred_audio_language: Some("jpn".into()),
            ..Default::default()
        };
        assert_eq!(preferences.initial_tracks(&source(), None), (Some(1), Some(4)));
        preferences.preferred_audio_language = Some("eng".into());
        assert_eq!(preferences.initial_tracks(&source(), None), (Some(2), Some(3)));
    }

    #[test]
    fn original_language_beats_a_flagged_dub() {
        let (source, item) = dubbed_film();
        assert_eq!(
            Preferences::default().initial_tracks(&source, Some(&item)),
            (Some(2), None)
        );
        assert_eq!(Preferences::default().initial_tracks(&source, None), (Some(1), Some(3)));
        let russian = Preferences {
            preferred_audio_language: Some("rus".into()),
            ..Default::default()
        };
        assert_eq!(russian.initial_tracks(&source, Some(&item)).0, Some(1));
    }

    #[test]
    fn original_default_keeps_subtitles_and_never_means_none() {
        let (dubbed_source, mut item) = dubbed_film();
        item.production_locations = Some(vec!["Russia".into()]);
        assert_eq!(
            Preferences::default().initial_tracks(&dubbed_source, Some(&item)),
            (Some(1), Some(3))
        );
        let preferences = Preferences {
            subtitle_mode: SubtitleMode::Never,
            ..Default::default()
        };
        assert_eq!(preferences.initial_tracks(&source(), None).1, None);
    }
}
