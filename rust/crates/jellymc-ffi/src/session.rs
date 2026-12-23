use std::hash::{DefaultHasher, Hash, Hasher};
use std::sync::Arc;

use jellymc_core::app::AppState;
use jellymc_core::models::{BaseItem, MediaSegment};
use jellymc_core::playback::PlaybackPlan;
use jellymc_core::preferences::PlaybackPreferences;
use jellymc_core::session::{
    ChapterMark, Continuation, PlaybackSession, PlayerEvent, SessionOptions, SessionSnapshot, StartOptions,
};
use jellymc_core::sleep_timer::SleepChoice;
use serde::Serialize;

use crate::bridges::{ChangeListener, Player, PlayerBridge, Subscription, subscription};
use crate::models::SleepTimerObject;
use crate::{CoreError, from_json, to_json};

#[derive(uniffi::Enum)]
pub enum EngineEvent {
    Position { seconds: f64, duration: Option<f64> },
    Paused { paused: bool },
    Buffering { buffering: bool },
    Ended,
    Failed { message: String },
}

impl From<EngineEvent> for PlayerEvent {
    fn from(event: EngineEvent) -> Self {
        match event {
            EngineEvent::Position { seconds, duration } => Self::Position { seconds, duration },
            EngineEvent::Paused { paused } => Self::Paused(paused),
            EngineEvent::Buffering { buffering } => Self::Buffering(buffering),
            EngineEvent::Ended => Self::Ended,
            EngineEvent::Failed { message } => Self::Failed(message),
        }
    }
}

#[uniffi::export(with_foreign)]
pub trait SessionHooks: Send + Sync {
    fn play_next(&self, item_json: String, continuing_json: String);
    fn finished(&self);
}

#[derive(uniffi::Record)]
pub struct SessionProgress {
    pub position: f64,
    pub duration: f64,
    pub is_paused: bool,
    pub is_buffering: bool,
    pub countdown: Option<i64>,
    pub has_ended: bool,
    pub current_chapter: Option<u32>,
    pub countdown_start: Option<f64>,
    pub details: u64,
}

#[derive(Serialize)]
#[serde(rename_all = "PascalCase")]
struct SessionDetails {
    plan: Option<PlaybackPlan>,
    error: Option<String>,
    segments: Vec<MediaSegment>,
    skippable: Option<MediaSegment>,
    next: Option<BaseItem>,
    max_bitrate: i64,
    chapters: Vec<ChapterMark>,
}

pub(crate) fn details_key(snapshot: &SessionSnapshot, chapters: &[ChapterMark]) -> u64 {
    let mut hasher = DefaultHasher::new();
    snapshot
        .plan
        .as_ref()
        .map(|plan| {
            (
                plan.url.as_str(),
                &plan.play_session_id,
                plan.audio_index,
                plan.subtitle_index,
            )
        })
        .hash(&mut hasher);
    snapshot.error.hash(&mut hasher);
    for segment in &snapshot.segments {
        (segment.start_ticks, segment.end_ticks).hash(&mut hasher);
    }
    snapshot
        .skippable
        .as_ref()
        .map(|segment| segment.start_ticks)
        .hash(&mut hasher);
    snapshot.next.as_ref().map(|next| &next.id).hash(&mut hasher);
    snapshot.max_bitrate.hash(&mut hasher);
    for chapter in chapters {
        (chapter.start.to_bits(), &chapter.name).hash(&mut hasher);
    }
    hasher.finish()
}

#[derive(uniffi::Object)]
pub struct CoreSession {
    session: Arc<PlaybackSession>,
}

impl CoreSession {
    pub(crate) fn new(
        app: &Arc<AppState>,
        item_json: &str,
        preferences_json: &str,
        continuing_json: &str,
        player: Arc<dyn PlayerBridge>,
        hooks: Arc<dyn SessionHooks>,
        sleep_timer: Arc<SleepTimerObject>,
    ) -> Result<Arc<Self>, CoreError> {
        let item: BaseItem = from_json(item_json)?;
        let preferences: PlaybackPreferences = from_json(preferences_json)?;
        let continuing: Continuation = from_json(continuing_json)?;
        let context = app.playback_context().ok_or_else(|| CoreError::Failed {
            message: "Not signed in.".into(),
        })?;
        let settings = app.snapshot().preferences;
        let session = PlaybackSession::new(
            item,
            context,
            Arc::new(Player(player)),
            SessionOptions {
                preferences,
                segment_actions: settings.segment_actions,
                autoplay_next: settings.autoplay_next,
                continuing,
            },
        );
        let next = hooks.clone();
        session.on_play_next(move |item, continuing| next.play_next(to_json(&item), to_json(&continuing)));
        session.on_finished(move || hooks.finished());
        let (stops, will_stop) = (sleep_timer.timer.clone(), sleep_timer.timer.clone());
        session.stops_at_end(move || stops.item_ended());
        session.will_stop_at_end(move || will_stop.choice() == SleepChoice::EndOfItem);
        let paused = Arc::downgrade(&session);
        sleep_timer.timer.on_fire(move || {
            if let Some(session) = paused.upgrade() {
                session.set_paused(true);
            }
        });
        Ok(Self::wrap(session))
    }

    pub(crate) fn wrap(session: Arc<PlaybackSession>) -> Arc<Self> {
        Arc::new(Self { session })
    }
}

#[uniffi::export(async_runtime = "tokio")]
impl CoreSession {
    pub fn item_json(&self) -> String {
        to_json(self.session.item())
    }

    pub fn title(&self) -> String {
        self.session.title()
    }

    pub fn subtitle(&self) -> Option<String> {
        self.session.subtitle()
    }

    pub fn log_name(&self) -> String {
        self.session.log_name()
    }

    pub fn progress(&self) -> SessionProgress {
        let snapshot = self.session.snapshot();
        let chapters = self.session.chapters();
        let position = snapshot.position;
        SessionProgress {
            details: details_key(&snapshot, &chapters),
            position,
            duration: snapshot.duration,
            is_paused: snapshot.is_paused,
            is_buffering: snapshot.is_buffering,
            countdown: snapshot.countdown,
            has_ended: snapshot.has_ended,
            current_chapter: chapters
                .iter()
                .rposition(|chapter| chapter.start <= position + 0.5)
                .map(|index| index as u32),
            countdown_start: self.session.countdown_start(),
        }
    }

    pub fn details_json(&self) -> String {
        let snapshot = self.session.snapshot();
        to_json(&SessionDetails {
            chapters: self.session.chapters(),
            plan: snapshot.plan,
            error: snapshot.error,
            segments: snapshot.segments,
            skippable: snapshot.skippable,
            next: snapshot.next,
            max_bitrate: snapshot.max_bitrate,
        })
    }

    pub fn subscribe(&self, listener: Arc<dyn ChangeListener>) -> Arc<Subscription> {
        subscription(self.session.clone(), |session| session.observers(), listener)
    }

    pub async fn start(&self, options_json: String) -> Result<(), CoreError> {
        let options: StartOptions = from_json(&options_json)?;
        self.session.start(options).await;
        Ok(())
    }

    pub fn handle(&self, event: EngineEvent) {
        self.session.handle(event.into());
    }

    pub fn skip_chapter(&self, forward: bool) {
        self.session.skip_chapter(forward);
    }

    pub fn preview_json(&self, seconds: f64) -> Option<String> {
        self.session.preview(seconds).map(|preview| to_json(&preview))
    }

    pub fn toggle_pause(&self) {
        self.session.toggle_pause();
    }

    pub fn set_paused(&self, paused: bool) {
        self.session.set_paused(paused);
    }

    pub fn end(&self) {
        self.session.end();
    }

    pub fn seek(&self, seconds: f64) {
        self.session.seek(seconds);
    }

    pub fn skip(&self, seconds: f64) {
        self.session.skip(seconds);
    }

    pub fn skip_segment(&self) {
        self.session.skip_segment();
    }

    pub fn dismiss_skip(&self) {
        self.session.dismiss_skip();
    }

    pub fn set_rate(&self, rate: f64) {
        self.session.set_rate(rate);
    }

    pub fn select_audio(&self, stream_index: i64) {
        self.session.select_audio(stream_index);
    }

    pub fn select_subtitle(&self, stream_index: Option<i64>) {
        self.session.select_subtitle(stream_index);
    }

    pub fn reload(&self, audio_index: Option<i64>, subtitle_index: Option<i64>, force_transcode: bool) {
        self.session.reload(audio_index, subtitle_index, force_transcode);
    }

    pub fn set_max_bitrate(&self, bits: i64) {
        self.session.set_max_bitrate(bits);
    }

    pub fn retry_with_transcode(&self) {
        self.session.retry_with_transcode();
    }

    pub fn play_next(&self, item_json: String) -> Result<(), CoreError> {
        self.session.play_next(from_json(&item_json)?);
        Ok(())
    }

    pub fn cancel_countdown(&self) {
        self.session.cancel_countdown();
    }

    pub fn stop(&self) {
        self.session.stop();
    }
}
