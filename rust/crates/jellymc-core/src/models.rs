use std::collections::{HashMap, HashSet};

use chrono::{DateTime, Utc};
use serde::{Deserialize, Deserializer, Serialize, Serializer};

use crate::json::{self, date_option};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(default, rename_all = "PascalCase")]
pub struct PublicSystemInfo {
    pub server_name: Option<String>,
    pub version: Option<String>,
    pub id: Option<String>,
    pub local_address: Option<String>,
    pub startup_wizard_completed: Option<bool>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(default, rename_all = "PascalCase")]
pub struct UserPolicy {
    pub is_administrator: Option<bool>,
    pub enable_media_playback: Option<bool>,
    pub enable_video_playback_transcoding: Option<bool>,
    pub enable_content_downloading: Option<bool>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(default, rename_all = "PascalCase")]
pub struct UserConfiguration {
    pub latest_items_excludes: Option<Vec<String>>,
    pub my_media_excludes: Option<Vec<String>>,
    pub ordered_views: Option<Vec<String>>,
    pub enable_next_episode_auto_play: Option<bool>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(default, rename_all = "PascalCase")]
pub struct User {
    pub id: String,
    pub name: Option<String>,
    pub server_id: Option<String>,
    pub primary_image_tag: Option<String>,
    pub policy: Option<UserPolicy>,
    pub configuration: Option<UserConfiguration>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(default, rename_all = "PascalCase")]
pub struct AuthenticationResult {
    pub user: User,
    pub access_token: String,
    pub server_id: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "PascalCase")]
pub struct ItemsPage<T> {
    pub items: Vec<T>,
    pub total_record_count: Option<i64>,
    pub start_index: Option<i64>,
}

impl<T> Default for ItemsPage<T> {
    fn default() -> Self {
        Self {
            items: Vec::new(),
            total_record_count: None,
            start_index: None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, Default)]
pub struct ItemKind(pub String);

impl ItemKind {
    pub const MOVIE: &'static str = "Movie";
    pub const SERIES: &'static str = "Series";
    pub const SEASON: &'static str = "Season";
    pub const EPISODE: &'static str = "Episode";
    pub const VIDEO: &'static str = "Video";
    pub const MUSIC_VIDEO: &'static str = "MusicVideo";
    pub const BOX_SET: &'static str = "BoxSet";
    pub const FOLDER: &'static str = "Folder";
    pub const COLLECTION_FOLDER: &'static str = "CollectionFolder";
    pub const USER_VIEW: &'static str = "UserView";
    pub const MUSIC_ALBUM: &'static str = "MusicAlbum";
    pub const MUSIC_ARTIST: &'static str = "MusicArtist";
    pub const AUDIO: &'static str = "Audio";
    pub const PLAYLIST: &'static str = "Playlist";
    pub const PERSON: &'static str = "Person";
    pub const TRAILER: &'static str = "Trailer";
    pub const PHOTO: &'static str = "Photo";
    pub const TV_CHANNEL: &'static str = "TvChannel";

    pub fn new(value: impl Into<String>) -> Self {
        Self(value.into())
    }

    pub fn is_video(&self) -> bool {
        matches!(
            self.0.as_str(),
            Self::MOVIE | Self::EPISODE | Self::VIDEO | Self::MUSIC_VIDEO | Self::TRAILER
        )
    }
}

impl Serialize for ItemKind {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        serializer.serialize_str(&self.0)
    }
}

impl<'de> Deserialize<'de> for ItemKind {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        String::deserialize(deserializer).map(Self)
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(default, rename_all = "PascalCase")]
pub struct UserItemData {
    pub playback_position_ticks: Option<i64>,
    pub play_count: Option<i64>,
    pub is_favorite: Option<bool>,
    pub played: Option<bool>,
    #[serde(with = "date_option")]
    pub last_played_date: Option<DateTime<Utc>>,
    pub played_percentage: Option<f64>,
    pub unplayed_item_count: Option<i64>,
}

impl UserItemData {
    pub fn marked(&self, played: bool) -> Self {
        let mut data = self.clone();
        data.played = Some(played);
        data.playback_position_ticks = Some(0);
        if played {
            data.unplayed_item_count = Some(0);
            data.played_percentage = Some(100.0);
        } else {
            data.played_percentage = None;
        }
        data
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
#[serde(default, rename_all = "PascalCase")]
pub struct NameIdPair {
    pub name: Option<String>,
    pub id: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
#[serde(default, rename_all = "PascalCase")]
pub struct Person {
    pub id: String,
    pub name: Option<String>,
    pub role: Option<String>,
    #[serde(rename = "Type")]
    pub person_type: Option<String>,
    pub primary_image_tag: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(default, rename_all = "PascalCase")]
pub struct Chapter {
    pub start_position_ticks: i64,
    pub name: Option<String>,
    pub image_tag: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(default, rename_all = "PascalCase")]
pub struct TrickplayInfo {
    pub width: i64,
    pub height: i64,
    pub tile_width: i64,
    pub tile_height: i64,
    pub thumbnail_count: i64,
    pub interval: i64,
    pub bandwidth: Option<i64>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(default, rename_all = "PascalCase")]
pub struct RemoteSession {
    pub id: String,
    pub device_name: Option<String>,
    pub device_id: Option<String>,
    pub client: Option<String>,
    pub supports_remote_control: Option<bool>,
    pub playable_media_types: Option<Vec<String>>,
    #[serde(with = "date_option")]
    pub last_activity_date: Option<DateTime<Utc>>,
    pub user_id: Option<String>,
    pub now_playing_item: Option<BaseItem>,
    pub play_state: Option<RemotePlayState>,
    #[serde(with = "date_option")]
    pub last_playback_check_in: Option<DateTime<Utc>>,
}

impl RemoteSession {
    pub fn title(&self) -> String {
        [self.device_name.clone(), self.client.clone()]
            .into_iter()
            .flatten()
            .filter(|part| !part.is_empty())
            .collect::<Vec<_>>()
            .join(" · ")
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(default, rename_all = "PascalCase")]
pub struct RemotePlayState {
    pub position_ticks: Option<i64>,
    pub is_paused: Option<bool>,
    pub can_seek: Option<bool>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(default, rename_all = "PascalCase")]
pub struct LibraryFilters {
    pub genres: Option<Vec<String>>,
    pub official_ratings: Option<Vec<String>>,
    pub years: Option<Vec<i64>>,
}

impl LibraryFilters {
    pub fn decades(&self) -> Vec<i64> {
        let mut decades: Vec<i64> = self
            .years
            .clone()
            .unwrap_or_default()
            .into_iter()
            .map(|year| year / 10 * 10)
            .collect::<HashSet<_>>()
            .into_iter()
            .collect();
        decades.sort_by(|a, b| b.cmp(a));
        decades
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(default, rename_all = "PascalCase")]
pub struct Recommendation {
    pub items: Option<Vec<BaseItem>>,
    pub recommendation_type: Option<String>,
    pub baseline_item_name: Option<String>,
    pub category_id: Option<String>,
}

impl Recommendation {
    pub fn title(&self) -> Option<String> {
        let name = self.baseline_item_name.clone()?;
        if name.is_empty() {
            return None;
        }
        let title = match self.recommendation_type.as_deref() {
            Some("SimilarToRecentlyPlayed" | "SimilarToLikedItem") => {
                format!("Because You Watched {name}")
            }
            Some("HasDirectorFromRecentlyPlayed" | "HasLikedDirector") => {
                format!("Top Movies by {name}")
            }
            Some("HasActorFromRecentlyPlayed" | "HasLikedActor") => {
                format!("Top Movies Starring {name}")
            }
            _ => return None,
        };
        Some(title)
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(default, rename_all = "PascalCase")]
pub struct ExternalUrl {
    pub name: Option<String>,
    pub url: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum MediaStreamKind {
    Video,
    Audio,
    Subtitle,
    EmbeddedImage,
    Data,
    Lyric,
    #[default]
    Unknown,
}

impl MediaStreamKind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Video => "Video",
            Self::Audio => "Audio",
            Self::Subtitle => "Subtitle",
            Self::EmbeddedImage => "EmbeddedImage",
            Self::Data => "Data",
            Self::Lyric => "Lyric",
            Self::Unknown => "unknown",
        }
    }
}

impl Serialize for MediaStreamKind {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        serializer.serialize_str(self.as_str())
    }
}

impl<'de> Deserialize<'de> for MediaStreamKind {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let raw = String::deserialize(deserializer)?;
        Ok(match raw.as_str() {
            "Video" => Self::Video,
            "Audio" => Self::Audio,
            "Subtitle" => Self::Subtitle,
            "EmbeddedImage" => Self::EmbeddedImage,
            "Data" => Self::Data,
            "Lyric" => Self::Lyric,
            _ => Self::Unknown,
        })
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(default, rename_all = "PascalCase")]
pub struct MediaStream {
    #[serde(rename = "Type")]
    pub kind: MediaStreamKind,
    pub index: i64,
    pub codec: Option<String>,
    pub codec_tag: Option<String>,
    pub language: Option<String>,
    pub title: Option<String>,
    pub display_title: Option<String>,
    pub is_default: Option<bool>,
    pub is_forced: Option<bool>,
    pub is_external: Option<bool>,
    pub is_text_subtitle_stream: Option<bool>,
    pub supports_external_stream: Option<bool>,
    pub delivery_method: Option<String>,
    pub delivery_url: Option<String>,
    pub path: Option<String>,
    pub width: Option<i64>,
    pub height: Option<i64>,
    pub bit_rate: Option<i64>,
    pub bit_depth: Option<i64>,
    pub channels: Option<i64>,
    pub channel_layout: Option<String>,
    pub sample_rate: Option<i64>,
    pub profile: Option<String>,
    pub level: Option<f64>,
    pub video_range: Option<String>,
    pub video_range_type: Option<String>,
    pub average_frame_rate: Option<f64>,
    pub is_interlaced: Option<bool>,
}

impl MediaStream {
    pub fn label(&self) -> String {
        if let Some(title) = self.display_title.clone().filter(|title| !title.is_empty()) {
            return title;
        }
        [
            self.title.clone(),
            self.language.clone(),
            self.codec.as_ref().map(|codec| codec.to_uppercase()),
        ]
        .into_iter()
        .flatten()
        .collect::<Vec<_>>()
        .join(" · ")
    }

    pub fn is_hdr(&self) -> bool {
        self.video_range_type
            .as_deref()
            .is_some_and(|range| range != "SDR" && range != "Unknown")
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(default, rename_all = "PascalCase")]
pub struct MediaSource {
    pub id: String,
    pub name: Option<String>,
    pub path: Option<String>,
    pub container: Option<String>,
    pub size: Option<i64>,
    pub bitrate: Option<i64>,
    pub run_time_ticks: Option<i64>,
    pub supports_direct_play: Option<bool>,
    pub supports_direct_stream: Option<bool>,
    pub supports_transcoding: Option<bool>,
    pub transcoding_url: Option<String>,
    pub transcoding_sub_protocol: Option<String>,
    pub transcoding_container: Option<String>,
    pub media_streams: Option<Vec<MediaStream>>,
    pub default_audio_stream_index: Option<i64>,
    pub default_subtitle_stream_index: Option<i64>,
    pub has_segments: Option<bool>,
    #[serde(rename = "ETag")]
    pub e_tag: Option<String>,
    pub is_remote: Option<bool>,
    pub required_http_headers: Option<HashMap<String, String>>,
    pub live_stream_id: Option<String>,
    pub requires_closing: Option<bool>,
}

impl MediaSource {
    pub fn streams(&self) -> Vec<MediaStream> {
        self.media_streams.clone().unwrap_or_default()
    }

    pub fn video_stream(&self) -> Option<MediaStream> {
        self.streams()
            .into_iter()
            .find(|stream| stream.kind == MediaStreamKind::Video)
    }

    pub fn audio_streams(&self) -> Vec<MediaStream> {
        self.streams()
            .into_iter()
            .filter(|stream| stream.kind == MediaStreamKind::Audio)
            .collect()
    }

    pub fn subtitle_streams(&self) -> Vec<MediaStream> {
        self.streams()
            .into_iter()
            .filter(|stream| stream.kind == MediaStreamKind::Subtitle)
            .collect()
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(default, rename_all = "PascalCase")]
pub struct BaseItem {
    pub id: String,
    pub name: Option<String>,
    pub original_title: Option<String>,
    pub server_id: Option<String>,
    #[serde(rename = "Type")]
    pub item_type: Option<ItemKind>,
    pub collection_type: Option<String>,
    pub media_type: Option<String>,
    pub overview: Option<String>,
    pub taglines: Option<Vec<String>>,
    pub production_year: Option<i64>,
    #[serde(with = "date_option")]
    pub premiere_date: Option<DateTime<Utc>>,
    #[serde(with = "date_option")]
    pub end_date: Option<DateTime<Utc>>,
    pub status: Option<String>,
    pub official_rating: Option<String>,
    pub community_rating: Option<f64>,
    pub critic_rating: Option<f64>,
    pub run_time_ticks: Option<i64>,
    pub genres: Option<Vec<String>>,
    pub studios: Option<Vec<NameIdPair>>,
    pub production_locations: Option<Vec<String>>,
    pub people: Option<Vec<Person>>,
    pub series_id: Option<String>,
    pub series_name: Option<String>,
    pub season_id: Option<String>,
    pub season_name: Option<String>,
    pub index_number: Option<i64>,
    pub index_number_end: Option<i64>,
    pub parent_index_number: Option<i64>,
    pub parent_id: Option<String>,
    pub is_folder: Option<bool>,
    pub child_count: Option<i64>,
    pub recursive_item_count: Option<i64>,
    pub image_tags: Option<HashMap<String, String>>,
    pub backdrop_image_tags: Option<Vec<String>>,
    pub parent_backdrop_item_id: Option<String>,
    pub parent_backdrop_image_tags: Option<Vec<String>>,
    pub parent_thumb_item_id: Option<String>,
    pub parent_thumb_image_tag: Option<String>,
    pub parent_logo_item_id: Option<String>,
    pub parent_logo_image_tag: Option<String>,
    pub series_primary_image_tag: Option<String>,
    pub image_blur_hashes: Option<HashMap<String, HashMap<String, String>>>,
    pub primary_image_aspect_ratio: Option<f64>,
    pub user_data: Option<UserItemData>,
    pub media_sources: Option<Vec<MediaSource>>,
    pub media_streams: Option<Vec<MediaStream>>,
    pub chapters: Option<Vec<Chapter>>,
    pub trickplay: Option<HashMap<String, HashMap<String, TrickplayInfo>>>,
    pub remote_trailers: Option<Vec<ExternalUrl>>,
    pub local_trailer_count: Option<i64>,
    pub special_feature_count: Option<i64>,
    pub container: Option<String>,
    pub width: Option<i64>,
    pub height: Option<i64>,
    pub location_type: Option<String>,
    pub role: Option<String>,
}

impl BaseItem {
    pub fn title(&self) -> String {
        self.name.clone().unwrap_or_else(|| "Untitled".into())
    }

    pub fn runtime(&self) -> Option<f64> {
        self.run_time_ticks.map(json::seconds)
    }

    pub fn resume_seconds(&self) -> f64 {
        self.user_data
            .as_ref()
            .and_then(|data| data.playback_position_ticks)
            .map(json::seconds)
            .unwrap_or(0.0)
    }

    pub fn is_played(&self) -> bool {
        self.user_data.as_ref().and_then(|data| data.played).unwrap_or(false)
    }

    pub fn is_favorite(&self) -> bool {
        self.user_data
            .as_ref()
            .and_then(|data| data.is_favorite)
            .unwrap_or(false)
    }

    pub fn progress(&self) -> Option<f64> {
        let position = self.user_data.as_ref()?.playback_position_ticks?;
        let total = self.run_time_ticks?;
        if position <= 0 || total <= 0 {
            return None;
        }
        Some((position as f64 / total as f64).min(1.0))
    }

    pub fn episode_label(&self) -> Option<String> {
        if self.item_type.as_ref()?.0 != ItemKind::EPISODE {
            return None;
        }
        let episode = self.index_number?;
        let season = self
            .parent_index_number
            .map(|number| format!("S{number}:"))
            .unwrap_or_default();
        Some(match self.index_number_end {
            Some(end) => format!("{season}E{episode}-{end}"),
            None => format!("{season}E{episode}"),
        })
    }

    pub fn subtitle(&self) -> Option<String> {
        match self.item_type.as_ref().map(|kind| kind.0.as_str()) {
            Some(kind) if kind == ItemKind::EPISODE => Some(
                [self.series_name.clone(), self.episode_label()]
                    .into_iter()
                    .flatten()
                    .collect::<Vec<_>>()
                    .join(" · "),
            ),
            Some(kind) if kind == ItemKind::SEASON => {
                if let Some(count) = self.child_count.or(self.recursive_item_count) {
                    return Some(format!("{count} episode{}", if count == 1 { "" } else { "s" }));
                }
                self.series_name.clone()
            }
            Some(kind) if kind == ItemKind::PERSON => self.role.clone(),
            _ => self.production_year.map(|year| year.to_string()),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(default, rename_all = "PascalCase")]
pub struct PlaybackInfoResponse {
    pub media_sources: Vec<MediaSource>,
    pub play_session_id: Option<String>,
    pub error_code: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub enum MediaSegmentKind {
    Intro,
    Outro,
    Recap,
    Preview,
    Commercial,
    #[default]
    Unknown,
}

impl MediaSegmentKind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Intro => "Intro",
            Self::Outro => "Outro",
            Self::Recap => "Recap",
            Self::Preview => "Preview",
            Self::Commercial => "Commercial",
            Self::Unknown => "Unknown",
        }
    }

    pub fn skip_label(self) -> &'static str {
        match self {
            Self::Intro => "Skip Intro",
            Self::Outro => "Skip Credits",
            Self::Recap => "Skip Recap",
            Self::Preview => "Skip Preview",
            Self::Commercial => "Skip Ad",
            Self::Unknown => "Skip",
        }
    }
}

impl Serialize for MediaSegmentKind {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        serializer.serialize_str(self.as_str())
    }
}

impl<'de> Deserialize<'de> for MediaSegmentKind {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let raw = String::deserialize(deserializer)?;
        Ok(match raw.as_str() {
            "Intro" => Self::Intro,
            "Outro" => Self::Outro,
            "Recap" => Self::Recap,
            "Preview" => Self::Preview,
            "Commercial" => Self::Commercial,
            _ => Self::Unknown,
        })
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(default, rename_all = "PascalCase")]
pub struct MediaSegment {
    pub id: Option<String>,
    pub item_id: Option<String>,
    #[serde(rename = "Type")]
    pub kind: MediaSegmentKind,
    pub start_ticks: i64,
    pub end_ticks: i64,
}

impl MediaSegment {
    pub fn start(&self) -> f64 {
        json::seconds(self.start_ticks)
    }

    pub fn end(&self) -> f64 {
        json::seconds(self.end_ticks)
    }
}
