use std::path::Path;
use std::sync::{Arc, OnceLock};

use jellymc_core::artwork;
use jellymc_core::captions::Captions;
use jellymc_core::client::RemoteTracks;
use jellymc_core::diagnostics::Diagnostics;
use jellymc_core::library::CardStyle;
use jellymc_core::models::{BaseItem, MediaSegmentKind, MediaSource};
use jellymc_core::playback::ExternalSubtitle;
use jellymc_core::preferences::Preferences;
use jellymc_core::presentation::{self, Unwatched};

use crate::app::CoreClient;
use crate::models::date;
use crate::{CoreError, from_json, to_json};

#[derive(uniffi::Record)]
pub struct TitledValue {
    pub title: String,
    pub value: String,
}

#[derive(uniffi::Enum)]
pub enum UnwatchedMark {
    None,
    Mark,
    Count { count: i64 },
}

fn item(json: &str) -> Option<BaseItem> {
    from_json(json).ok()
}

fn style(name: &str) -> CardStyle {
    if name == "landscape" {
        CardStyle::Landscape
    } else {
        CardStyle::Poster
    }
}

fn titled(pairs: Vec<(String, String)>) -> Vec<TitledValue> {
    pairs
        .into_iter()
        .map(|(title, value)| TitledValue { title, value })
        .collect()
}

#[uniffi::export]
pub fn artwork_url(kind: String, item_json: String, client: Arc<CoreClient>, width: i64) -> Option<String> {
    let item = item(&item_json)?;
    let client = &client.client;
    let url = match kind.as_str() {
        "primary" => artwork::primary(&item, client, width),
        "poster" => artwork::poster(&item, client, width),
        "landscape" => artwork::landscape(&item, client, width),
        "backdrop" => artwork::backdrop(&item, client, width),
        "logo" => artwork::logo(&item, client, width),
        "readableLogo" => artwork::readable_logo(&item, client, width),
        _ => None,
    };
    url.map(String::from)
}

#[uniffi::export]
pub fn blur_hash_lightness(hash: String) -> Option<f64> {
    artwork::blur_hash_lightness(&hash)
}

#[uniffi::export]
pub fn presentation_meta_line(item_json: String, now: f64, episode_label: bool) -> String {
    item(&item_json)
        .map(|item| presentation::meta_line(&item, date(now), episode_label))
        .unwrap_or_default()
}

#[uniffi::export]
pub fn presentation_card_lines(item_json: String, style_name: String, on_parent: bool) -> Vec<String> {
    let (title, subtitle) = item(&item_json)
        .map(|item| presentation::card_lines(&item, style(&style_name), on_parent))
        .unwrap_or_default();
    vec![title, subtitle]
}

#[uniffi::export]
pub fn presentation_plain_text(html: String) -> String {
    presentation::plain_text(&html)
}

#[uniffi::export]
pub fn presentation_ratings(item_json: String) -> Vec<String> {
    item(&item_json)
        .map(|item| presentation::ratings(&item))
        .unwrap_or_default()
}

#[uniffi::export]
pub fn presentation_credits(item_json: String) -> Vec<TitledValue> {
    titled(
        item(&item_json)
            .map(|item| presentation::credits(&item))
            .unwrap_or_default(),
    )
}

#[uniffi::export]
pub fn presentation_cast_and_crew_json(item_json: String) -> String {
    to_json(
        &item(&item_json)
            .map(|item| presentation::cast_and_crew(&item))
            .unwrap_or_default(),
    )
}

#[uniffi::export]
pub fn presentation_unwatched(item_json: String) -> UnwatchedMark {
    match item(&item_json).map(|item| presentation::unwatched(&item)) {
        Some(Unwatched::Mark) => UnwatchedMark::Mark,
        Some(Unwatched::Count(count)) => UnwatchedMark::Count { count },
        _ => UnwatchedMark::None,
    }
}

#[uniffi::export]
pub fn presentation_play_label(playable_json: String, page_json: String) -> String {
    match (item(&playable_json), item(&page_json)) {
        (Some(playable), Some(page)) => presentation::play_label(&playable, &page),
        _ => "Play".into(),
    }
}

#[uniffi::export]
pub fn presentation_media_rows(source_json: String) -> Vec<TitledValue> {
    titled(
        from_json(&source_json)
            .map(|source| presentation::media_rows(&source))
            .unwrap_or_default(),
    )
}

#[uniffi::export]
pub fn presentation_clock_time(seconds_since_1970: f64) -> String {
    presentation::clock(date(seconds_since_1970))
}

pub(crate) fn diagnostics() -> &'static Arc<Diagnostics> {
    static DIAGNOSTICS: OnceLock<Arc<Diagnostics>> = OnceLock::new();
    DIAGNOSTICS.get_or_init(|| Arc::new(Diagnostics::new()))
}

#[uniffi::export]
pub fn diagnostics_record(category: String, message: String) {
    diagnostics().record(&category, &message);
}

#[uniffi::export]
pub fn diagnostics_text() -> String {
    diagnostics().text()
}

#[uniffi::export]
pub fn diagnostics_persist(directory: String) -> Result<(), CoreError> {
    diagnostics()
        .persist(Path::new(&directory))
        .map_err(|error| CoreError::Failed {
            message: error.to_string(),
        })
}

#[uniffi::export]
pub fn web_vtt_url(subtitle_json: String) -> Option<String> {
    let subtitle: ExternalSubtitle = from_json(&subtitle_json).ok()?;
    Some(subtitle.web_vtt_url().into())
}

#[uniffi::export]
pub fn pin_is_valid(pin: String) -> bool {
    jellymc_core::lock::is_valid(&pin)
}

#[derive(uniffi::Object)]
pub struct CaptionsObject {
    captions: Captions,
}

#[uniffi::export]
impl CaptionsObject {
    #[uniffi::constructor]
    pub fn parsing(source: String) -> Arc<Self> {
        Arc::new(Self {
            captions: Captions::parse(&source),
        })
    }

    pub fn text_at(&self, time: f64) -> Option<String> {
        self.captions.text_at(time)
    }

    pub fn cue_count(&self) -> i64 {
        self.captions.cues.len() as i64
    }

    pub fn first_start(&self) -> Option<f64> {
        self.captions.cues.first().map(|cue| cue.start)
    }
}

#[uniffi::export(async_runtime = "tokio")]
impl CoreClient {
    pub fn base_url(&self) -> String {
        self.client.base_url.clone()
    }

    pub fn token(&self) -> Option<String> {
        self.client.token.clone()
    }

    pub fn user_id(&self) -> Option<String> {
        self.client.user_id.clone()
    }

    pub async fn send_log(&self, text: String) -> Result<(), CoreError> {
        Ok(self.client.send_log(&text).await?)
    }

    pub async fn remote_sessions_json(&self) -> Result<String, CoreError> {
        Ok(to_json(&self.client.remote_sessions().await?))
    }

    pub async fn play(
        &self,
        item_id: String,
        session_id: String,
        start: Option<f64>,
        media_source_id: Option<String>,
        audio_index: Option<i64>,
        subtitle_index: Option<i64>,
    ) -> Result<(), CoreError> {
        let tracks = RemoteTracks {
            media_source_id,
            audio_index,
            subtitle_index,
        };
        Ok(self.client.play(&item_id, &session_id, start, tracks).await?)
    }
}

#[derive(uniffi::Record)]
pub struct InitialTracks {
    pub audio: Option<i64>,
    pub subtitle: Option<i64>,
}

#[uniffi::export]
pub fn initial_tracks(preferences_json: String, source_json: String, item_json: Option<String>) -> InitialTracks {
    let preferences: Preferences = from_json(&preferences_json).unwrap_or_default();
    let Ok(source) = from_json::<MediaSource>(&source_json) else {
        return InitialTracks {
            audio: None,
            subtitle: None,
        };
    };
    let item = item_json.as_deref().and_then(item);
    let (audio, subtitle) = preferences.initial_tracks(&source, item.as_ref());
    InitialTracks { audio, subtitle }
}

#[uniffi::export]
pub fn default_segment_action(kind: String) -> String {
    jellymc_core::preferences::default_segment_action(MediaSegmentKind::from_name(&kind))
        .as_str()
        .to_string()
}

#[uniffi::export]
pub fn presentation_person_card(person_json: String) -> Option<String> {
    let person = from_json(&person_json).ok()?;
    Some(to_json(&presentation::person_card(&person)))
}

#[uniffi::export]
pub fn home_shows_latest(view_json: String) -> bool {
    item(&view_json).is_some_and(|view| jellymc_core::home::shows_latest(&view))
}
