use std::collections::{BTreeMap, HashSet};
use std::sync::{Arc, Mutex, Weak};
use std::time::Duration;

use tokio::runtime::Handle;
use tokio::task::JoinHandle;

use crate::client::{JellyfinClient, Result};
use crate::diagnostics::Diagnostics;
use crate::json;
use crate::models::{BaseItem, ItemKind, MediaSegment, MediaSegmentKind, TrickplayInfo};
use crate::observe::Observers;
use crate::outbox::Outbox;
use crate::playback::{
    PlanRequest, PlayMethod, PlaybackInfoRequest, PlaybackPlan, PlaybackReport, TrickplayFrame, TrickplayPreview,
};
use crate::preferences::{PlaybackPreferences, SegmentAction, default_segment_action};
use crate::profiles::{self, PlayerKind};

#[derive(Debug, Clone, PartialEq)]
pub enum PlayerEvent {
    Position { seconds: f64, duration: Option<f64> },
    Paused(bool),
    Buffering(bool),
    Ended,
    Failed(String),
}

pub trait PlayerEngine: Send + Sync {
    fn kind(&self) -> PlayerKind;
    fn load(&self, plan: &PlaybackPlan);
    fn play(&self);
    fn pause(&self);
    fn seek(&self, seconds: f64);
    fn set_rate(&self, rate: f64);
    fn select_audio(&self, stream_index: i64, plan: &PlaybackPlan) -> bool;
    fn select_subtitle(&self, stream_index: Option<i64>, plan: &PlaybackPlan) -> bool;
    fn stop(&self);
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "PascalCase", default)]
pub struct Continuation {
    pub queue: Vec<BaseItem>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct SessionOptions {
    pub preferences: PlaybackPreferences,
    pub segment_actions: BTreeMap<MediaSegmentKind, SegmentAction>,
    pub autoplay_next: bool,
    pub continuing: Continuation,
}

impl Default for SessionOptions {
    fn default() -> Self {
        Self {
            preferences: PlaybackPreferences::default(),
            segment_actions: BTreeMap::new(),
            autoplay_next: true,
            continuing: Continuation::default(),
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, serde::Deserialize)]
#[serde(rename_all = "PascalCase", default)]
pub struct StartOptions {
    pub at: Option<f64>,
    pub audio_index: Option<i64>,
    pub subtitle_index: Option<i64>,
    pub media_source_id: Option<String>,
    pub local: Option<PlaybackPlan>,
}

#[derive(Default)]
pub struct NowPlaying {
    current: Mutex<Weak<PlaybackSession>>,
}

impl NowPlaying {
    pub fn current(&self) -> Option<Arc<PlaybackSession>> {
        self.current.lock().unwrap().upgrade()
    }

    fn set(&self, session: &Arc<PlaybackSession>) {
        *self.current.lock().unwrap() = Arc::downgrade(session);
    }

    fn clear(&self, session: &PlaybackSession) {
        let mut current = self.current.lock().unwrap();
        if std::ptr::eq(current.as_ptr(), session) {
            *current = Weak::new();
        }
    }
}

#[derive(Clone)]
pub struct PlaybackContext {
    pub client: JellyfinClient,
    pub outbox: Arc<Outbox>,
    pub diagnostics: Arc<Diagnostics>,
    pub runtime: Handle,
    pub now_playing: Arc<NowPlaying>,
}

#[derive(Debug, Clone, PartialEq, serde::Serialize)]
#[serde(rename_all = "PascalCase")]
pub struct ChapterMark {
    pub start: f64,
    pub name: String,
}

#[derive(Debug, Clone, PartialEq, serde::Serialize)]
#[serde(rename_all = "PascalCase")]
pub struct SessionSnapshot {
    pub plan: Option<PlaybackPlan>,
    pub position: f64,
    pub duration: f64,
    pub is_paused: bool,
    pub is_buffering: bool,
    pub error: Option<String>,
    pub segments: Vec<MediaSegment>,
    pub skippable: Option<MediaSegment>,
    pub next: Option<BaseItem>,
    pub countdown: Option<i64>,
    pub has_ended: bool,
    pub max_bitrate: i64,
}

struct State {
    snapshot: SessionSnapshot,
    preferences: PlaybackPreferences,
    trickplay: Option<TrickplayInfo>,
    chapter_list: Vec<crate::models::Chapter>,
    auto_skipped: HashSet<i64>,
    dismissed_skip: HashSet<i64>,
    countdown_dismissed: bool,
    started: bool,
    is_local: bool,
    report_task: Option<JoinHandle<()>>,
    countdown_task: Option<JoinHandle<()>>,
}

type Hook<T> = Mutex<Option<Arc<T>>>;
type PlayNextHook = dyn Fn(BaseItem, Continuation) + Send + Sync;
type FinishedHook = dyn Fn() + Send + Sync;
type AskHook = dyn Fn() -> bool + Send + Sync;

pub struct PlaybackSession {
    item: BaseItem,
    context: PlaybackContext,
    engine: Arc<dyn PlayerEngine>,
    queue: Vec<BaseItem>,
    segment_actions: BTreeMap<MediaSegmentKind, SegmentAction>,
    autoplay_next: bool,
    state: Mutex<State>,
    observers: Observers,
    on_play_next: Hook<PlayNextHook>,
    on_finished: Hook<FinishedHook>,
    stops_at_end: Hook<AskHook>,
    will_stop_at_end: Hook<AskHook>,
    this: Weak<PlaybackSession>,
}

impl PlaybackSession {
    pub fn new(
        item: BaseItem,
        context: PlaybackContext,
        engine: Arc<dyn PlayerEngine>,
        options: SessionOptions,
    ) -> Arc<Self> {
        let duration = item.runtime().unwrap_or(0.0);
        Arc::new_cyclic(|this| Self {
            context,
            engine,
            queue: options.continuing.queue,
            segment_actions: options.segment_actions,
            autoplay_next: options.autoplay_next,
            state: Mutex::new(State {
                snapshot: SessionSnapshot {
                    plan: None,
                    position: 0.0,
                    duration,
                    is_paused: false,
                    is_buffering: true,
                    error: None,
                    segments: Vec::new(),
                    skippable: None,
                    next: None,
                    countdown: None,
                    has_ended: false,
                    max_bitrate: options.preferences.max_bitrate,
                },
                preferences: options.preferences,
                trickplay: None,
                chapter_list: Vec::new(),
                auto_skipped: HashSet::new(),
                dismissed_skip: HashSet::new(),
                countdown_dismissed: false,
                started: false,
                is_local: false,
                report_task: None,
                countdown_task: None,
            }),
            observers: Observers::default(),
            on_play_next: Mutex::default(),
            on_finished: Mutex::default(),
            stops_at_end: Mutex::default(),
            will_stop_at_end: Mutex::default(),
            this: this.clone(),
            item,
        })
    }

    pub fn item(&self) -> &BaseItem {
        &self.item
    }

    pub fn snapshot(&self) -> SessionSnapshot {
        self.state.lock().unwrap().snapshot.clone()
    }

    pub fn observers(&self) -> &Observers {
        &self.observers
    }

    pub fn on_play_next(&self, hook: impl Fn(BaseItem, Continuation) + Send + Sync + 'static) {
        *self.on_play_next.lock().unwrap() = Some(Arc::new(hook));
    }

    pub fn on_finished(&self, hook: impl Fn() + Send + Sync + 'static) {
        *self.on_finished.lock().unwrap() = Some(Arc::new(hook));
    }

    pub fn stops_at_end(&self, hook: impl Fn() -> bool + Send + Sync + 'static) {
        *self.stops_at_end.lock().unwrap() = Some(Arc::new(hook));
    }

    pub fn will_stop_at_end(&self, hook: impl Fn() -> bool + Send + Sync + 'static) {
        *self.will_stop_at_end.lock().unwrap() = Some(Arc::new(hook));
    }

    pub fn title(&self) -> String {
        if self.is_episode() {
            self.item.series_name.clone().unwrap_or_else(|| self.item.title())
        } else {
            self.item.title()
        }
    }

    pub fn subtitle(&self) -> Option<String> {
        if self.is_episode() {
            Some(
                [self.item.episode_label(), self.item.name.clone()]
                    .into_iter()
                    .flatten()
                    .collect::<Vec<_>>()
                    .join(" · "),
            )
        } else {
            self.item.production_year.map(|year| year.to_string())
        }
    }

    pub fn log_name(&self) -> String {
        [Some(self.title()), self.subtitle()]
            .into_iter()
            .flatten()
            .collect::<Vec<_>>()
            .join(" ")
    }

    fn is_episode(&self) -> bool {
        self.item
            .item_type
            .as_ref()
            .is_some_and(|kind| kind.0 == ItemKind::EPISODE)
    }

    fn update(&self, change: impl FnOnce(&mut State)) {
        change(&mut self.state.lock().unwrap());
        self.observers.notify();
    }

    fn record(&self, message: &str) {
        self.context.diagnostics.record("playback", message);
    }

    fn spawn(&self, task: impl Future<Output = ()> + Send + 'static) -> JoinHandle<()> {
        self.context.runtime.spawn(task)
    }

    pub async fn start(self: &Arc<Self>, options: StartOptions) {
        let start_seconds = options
            .at
            .or_else(|| self.context.outbox.position(&self.item.id))
            .unwrap_or_else(|| self.item.resume_seconds());
        if let Some(mut local) = options.local {
            self.state.lock().unwrap().is_local = true;
            local.start_seconds = start_seconds;
            local.audio_index = options.audio_index.or(local.audio_index);
            local.subtitle_index = options.subtitle_index;
            self.open(local);
            self.record(&format!(
                "{}: downloaded file via {}",
                self.item.title(),
                self.engine.kind().raw()
            ));
            self.load_details_later();
            return;
        }
        let request = PlanRequest {
            media_source_id: options.media_source_id,
            start_seconds,
            audio_index: options.audio_index,
            subtitle_index: options.subtitle_index,
        };
        match self.make_plan(request, false).await {
            Ok(plan) => {
                let summary = plan.log_summary();
                self.open(plan);
                self.record(&format!(
                    "{} [{}]: {summary}, via {}",
                    self.log_name(),
                    self.item.id,
                    self.engine.kind().raw()
                ));
            }
            Err(error) => {
                self.update(|state| state.snapshot.error = Some(error.message.clone()));
                self.record(&format!("{}: {}", self.item.title(), error.message));
            }
        }
        self.load_details_later();
    }

    async fn make_plan(&self, request: PlanRequest, force_transcode: bool) -> Result<PlaybackPlan> {
        let mut preferences = self.state.lock().unwrap().preferences.clone();
        if force_transcode {
            preferences.force_transcode = true;
        }
        let source = request
            .media_source_id
            .clone()
            .or_else(|| {
                self.item
                    .media_sources
                    .as_ref()
                    .and_then(|sources| sources.first())
                    .map(|source| source.id.clone())
            })
            .unwrap_or_else(|| self.item.id.clone());
        let client = &self.context.client;
        let mut body = PlaybackInfoRequest::new(profiles::profile(self.engine.kind(), &preferences));
        body.user_id = client.user_id.clone();
        body.max_streaming_bitrate = Some(preferences.max_bitrate);
        body.start_time_ticks = Some(json::from_seconds(request.start_seconds));
        body.audio_stream_index = request.audio_index;
        body.subtitle_stream_index = Some(request.subtitle_index.unwrap_or(-1));
        body.media_source_id = Some(source.clone());
        body.enable_direct_play = !force_transcode;
        let response = client.playback_info(&self.item.id, &body).await?;
        let request = PlanRequest {
            media_source_id: Some(source),
            ..request
        };
        PlaybackPlan::make(&self.item.id, &response, &request, client)
    }

    fn open(self: &Arc<Self>, plan: PlaybackPlan) {
        self.context.now_playing.set(self);
        {
            let mut state = self.state.lock().unwrap();
            state.snapshot.plan = Some(plan.clone());
            state.snapshot.error = None;
            state.snapshot.has_ended = false;
            state.snapshot.is_buffering = true;
            state.snapshot.position = plan.start_seconds;
        }
        self.engine.load(&plan);
        self.state.lock().unwrap().started = true;
        let report = PlaybackReport::new(&plan, plan.start_seconds, false);
        let client = self.context.client.clone();
        self.spawn(async move { client.report_start(&report).await });
        self.start_reporting();
        self.observers.notify();
    }

    fn load_details_later(self: &Arc<Self>) {
        let session = self.clone();
        self.spawn(async move { session.load_segments_and_next().await });
    }

    async fn load_segments_and_next(&self) {
        let client = &self.context.client;
        let mut detailed = self.item.clone();
        if (detailed.trickplay.is_none() || detailed.chapters.is_none())
            && let Ok(full) = client.item(&self.item.id).await
        {
            detailed = full;
        }
        let source = self.snapshot().plan.map(|plan| plan.source.id);
        self.update(|state| {
            state.chapter_list = detailed.chapters.clone().unwrap_or_default();
            if let Some(source) = &source {
                state.trickplay = TrickplayFrame::info_for(&detailed, source, 320);
            }
        });
        if let Ok(mut segments) = client.media_segments(&self.item.id).await {
            segments.sort_by_key(|segment| segment.start_ticks);
            self.update(|state| state.snapshot.segments = segments);
        }
        let next = match self.queue.first() {
            Some(queued) => Some(queued.clone()),
            None => self.next_episode().await,
        };
        if next.is_some() {
            self.update(|state| state.snapshot.next = next);
        }
    }

    async fn next_episode(&self) -> Option<BaseItem> {
        if !self.is_episode() {
            return None;
        }
        let series_id = self.item.series_id.as_deref()?;
        let episodes = self.context.client.episodes(series_id, None).await.ok()?;
        let index = episodes.iter().position(|episode| episode.id == self.item.id)?;
        episodes.get(index + 1).cloned()
    }

    pub fn chapters(&self) -> Vec<ChapterMark> {
        let mut list: Vec<ChapterMark> = self
            .state
            .lock()
            .unwrap()
            .chapter_list
            .iter()
            .map(|chapter| ChapterMark {
                start: json::seconds(chapter.start_position_ticks),
                name: chapter.name.clone().unwrap_or_default(),
            })
            .collect();
        list.sort_by(|a, b| a.start.total_cmp(&b.start));
        if list.len() > 1 { list } else { Vec::new() }
    }

    pub fn current_chapter(&self) -> Option<usize> {
        let position = self.snapshot().position;
        self.chapters()
            .iter()
            .rposition(|chapter| chapter.start <= position + 0.5)
    }

    pub fn skip_chapter(self: &Arc<Self>, forward: bool) {
        let list = self.chapters();
        if list.is_empty() {
            return;
        }
        let position = self.snapshot().position;
        let current = self.current_chapter().map_or(-1, |index| index as i64);
        if forward {
            if let Some(next) = list.get((current + 1) as usize) {
                self.seek(next.start);
            }
        } else if current >= 0 && position - list[current as usize].start > 3.0 {
            self.seek(list[current as usize].start);
        } else {
            self.seek(list[(current - 1).max(0) as usize].start);
        }
    }

    pub fn preview(&self, seconds: f64) -> Option<TrickplayPreview> {
        let (info, source) = {
            let state = self.state.lock().unwrap();
            (
                state.trickplay.clone()?,
                state.snapshot.plan.as_ref()?.source.id.clone(),
            )
        };
        let frame = TrickplayFrame::new(&info, seconds)?;
        let tile = self
            .context
            .client
            .trickplay_tile_url(&self.item.id, info.width, frame.tile_index, &source)?;
        Some(TrickplayPreview { tile, frame })
    }

    pub fn toggle_pause(&self) {
        if self.snapshot().is_paused {
            self.engine.play();
        } else {
            self.engine.pause();
        }
    }

    pub fn set_paused(&self, paused: bool) {
        if paused {
            self.engine.pause();
        } else {
            self.engine.play();
        }
    }

    pub fn end(&self) {
        self.stop();
        self.finished();
    }

    pub fn seek(&self, seconds: f64) {
        let duration = self.snapshot().duration;
        let target = if duration > 0.0 {
            seconds.min(duration - 1.0)
        } else {
            seconds
        }
        .max(0.0);
        self.engine.seek(target);
        self.update(|state| state.snapshot.position = target);
        self.report_now();
    }

    pub fn skip(&self, seconds: f64) {
        self.seek(self.snapshot().position + seconds);
    }

    pub fn skip_segment(self: &Arc<Self>) {
        let snapshot = self.snapshot();
        let Some(segment) = snapshot.skippable else {
            return;
        };
        if segment.kind == MediaSegmentKind::Outro
            && let Some(next) = snapshot.next
        {
            self.play_next(next);
            return;
        }
        self.seek(segment.end());
        self.update(|state| state.snapshot.skippable = None);
    }

    pub fn dismiss_skip(&self) {
        self.update(|state| {
            if let Some(segment) = state.snapshot.skippable.take() {
                state.dismissed_skip.insert(segment.start_ticks);
            }
        });
    }

    pub fn set_rate(&self, rate: f64) {
        self.engine.set_rate(rate);
    }

    pub fn select_audio(self: &Arc<Self>, stream_index: i64) {
        let Some(plan) = self.snapshot().plan else {
            return;
        };
        if plan.audio_index == Some(stream_index) {
            return;
        }
        if self.engine.select_audio(stream_index, &plan) {
            self.update(|state| {
                if let Some(plan) = state.snapshot.plan.as_mut() {
                    plan.audio_index = Some(stream_index);
                }
            });
            self.report_now();
        } else {
            self.reload(Some(stream_index), plan.subtitle_index, false);
        }
    }

    pub fn select_subtitle(self: &Arc<Self>, stream_index: Option<i64>) {
        let Some(plan) = self.snapshot().plan else {
            return;
        };
        if plan.subtitle_index == stream_index {
            return;
        }
        if self.engine.select_subtitle(stream_index, &plan) {
            self.update(|state| {
                if let Some(plan) = state.snapshot.plan.as_mut() {
                    plan.subtitle_index = stream_index;
                }
            });
            self.report_now();
        } else {
            self.reload(plan.audio_index, stream_index, false);
        }
    }

    pub fn reload(self: &Arc<Self>, audio_index: Option<i64>, subtitle_index: Option<i64>, force_transcode: bool) {
        let snapshot = self.snapshot();
        let Some(old) = snapshot.plan else {
            return;
        };
        let at = snapshot.position;
        let stopped = PlaybackReport::new(&old, at, snapshot.is_paused);
        let session = self.clone();
        self.spawn(async move {
            session.context.client.report_stopped(&stopped).await;
            let request = PlanRequest {
                media_source_id: Some(old.source.id.clone()),
                start_seconds: at,
                audio_index,
                subtitle_index,
            };
            match session.make_plan(request, force_transcode).await {
                Ok(plan) => {
                    let summary = plan.log_summary();
                    session.open(plan);
                    let mbps = session.snapshot().max_bitrate / 1_000_000;
                    session.record(&format!("{}: now {summary}, at {mbps} Mbps max", session.item.title()));
                }
                Err(error) => {
                    session.update(|state| state.snapshot.error = Some(error.message.clone()));
                    session.record(&format!(
                        "{}: could not change the stream: {}",
                        session.item.title(),
                        error.message
                    ));
                }
            }
        });
    }

    pub fn set_max_bitrate(self: &Arc<Self>, bits: i64) {
        let snapshot = self.snapshot();
        let Some(plan) = snapshot.plan else {
            return;
        };
        if bits == snapshot.max_bitrate {
            return;
        }
        self.update(|state| {
            state.snapshot.max_bitrate = bits;
            state.preferences.max_bitrate = bits;
        });
        self.reload(plan.audio_index, plan.subtitle_index, false);
    }

    pub fn retry_with_transcode(self: &Arc<Self>) {
        if let Some(plan) = self.snapshot().plan {
            self.reload(plan.audio_index, plan.subtitle_index, true);
        }
    }

    pub fn play_next(&self, item: BaseItem) {
        self.update(|state| {
            if let Some(task) = &state.countdown_task {
                task.abort();
            }
            state.snapshot.countdown = None;
        });
        self.stop();
        let rest = if self.queue.first().is_some_and(|queued| queued.id == item.id) {
            self.queue[1..].to_vec()
        } else {
            Vec::new()
        };
        let hook = self.on_play_next.lock().unwrap().clone();
        if let Some(hook) = hook {
            hook(item, Continuation { queue: rest });
        }
    }

    pub fn cancel_countdown(&self) {
        self.update(|state| {
            if let Some(task) = &state.countdown_task {
                task.abort();
            }
            state.snapshot.countdown = None;
            state.countdown_dismissed = true;
        });
    }

    pub fn stop(&self) {
        let (plan, position, is_paused, duration, is_local) = {
            let mut state = self.state.lock().unwrap();
            if !state.started {
                return;
            }
            state.started = false;
            if let Some(task) = state.report_task.take() {
                task.abort();
            }
            if let Some(task) = &state.countdown_task {
                task.abort();
            }
            let snapshot = &state.snapshot;
            (
                snapshot.plan.clone(),
                snapshot.position,
                snapshot.is_paused,
                snapshot.duration,
                state.is_local,
            )
        };
        self.context.now_playing.clear(self);
        self.engine.stop();
        if let Some(plan) = plan {
            let report = PlaybackReport::new(&plan, position, is_paused);
            let client = self.context.client.clone();
            self.spawn(async move { client.report_stopped(&report).await });
        }
        if is_local {
            self.context.outbox.add(&self.item.id, position, duration);
            let context = self.context.clone();
            self.spawn(async move { context.outbox.flush(&context.client, &context.diagnostics).await });
        }
        self.observers.notify();
    }

    fn finished(&self) {
        let hook = self.on_finished.lock().unwrap().clone();
        if let Some(hook) = hook {
            hook();
        }
    }

    fn ask(hook: &Hook<AskHook>) -> Option<bool> {
        let hook = hook.lock().unwrap().clone();
        hook.map(|hook| hook())
    }

    pub fn handle(self: &Arc<Self>, event: PlayerEvent) {
        match event {
            PlayerEvent::Position { seconds, duration } => {
                self.update(|state| {
                    state.snapshot.position = seconds;
                    if let Some(duration) = duration.filter(|duration| *duration > 0.0) {
                        state.snapshot.duration = duration;
                    }
                    state.snapshot.is_buffering = false;
                });
                self.update_segments();
                self.update_countdown();
            }
            PlayerEvent::Paused(paused) => {
                if paused == self.snapshot().is_paused {
                    return;
                }
                self.update(|state| state.snapshot.is_paused = paused);
                self.report_now();
            }
            PlayerEvent::Buffering(buffering) => self.update(|state| state.snapshot.is_buffering = buffering),
            PlayerEvent::Ended => {
                self.update(|state| state.snapshot.has_ended = true);
                let (next, dismissed) = {
                    let state = self.state.lock().unwrap();
                    (state.snapshot.next.clone(), state.countdown_dismissed)
                };
                if Self::ask(&self.stops_at_end) == Some(true) {
                    self.stop();
                    self.finished();
                } else if let Some(next) = next.filter(|_| self.autoplay_next && !dismissed) {
                    self.play_next(next);
                } else {
                    self.stop();
                    self.finished();
                }
            }
            PlayerEvent::Failed(message) => {
                self.update(|state| state.snapshot.error = Some(message.clone()));
                self.record(&format!("{}: engine: {message}", self.log_name()));
            }
        }
    }

    fn update_segments(self: &Arc<Self>) {
        enum Act {
            Nothing,
            Seek(f64),
            PlayNext(Box<BaseItem>),
        }
        let act = {
            let mut state = self.state.lock().unwrap();
            let ticks = json::from_seconds(state.snapshot.position);
            let current = state
                .snapshot
                .segments
                .iter()
                .find(|segment| ticks >= segment.start_ticks && ticks < segment.end_ticks - 5_000_000)
                .cloned();
            match current {
                None => {
                    state.snapshot.skippable = None;
                    Act::Nothing
                }
                Some(segment) => {
                    let action = self
                        .segment_actions
                        .get(&segment.kind)
                        .copied()
                        .unwrap_or_else(|| default_segment_action(segment.kind));
                    match action {
                        SegmentAction::Skip if !state.auto_skipped.contains(&segment.start_ticks) => {
                            state.auto_skipped.insert(segment.start_ticks);
                            match state.snapshot.next.clone() {
                                Some(next) if segment.kind == MediaSegmentKind::Outro && self.autoplay_next => {
                                    Act::PlayNext(Box::new(next))
                                }
                                _ => Act::Seek(segment.end()),
                            }
                        }
                        SegmentAction::Ask if !state.dismissed_skip.contains(&segment.start_ticks) => {
                            state.snapshot.skippable = Some(segment);
                            Act::Nothing
                        }
                        _ => {
                            state.snapshot.skippable = None;
                            Act::Nothing
                        }
                    }
                }
            }
        };
        self.observers.notify();
        match act {
            Act::Nothing => {}
            Act::Seek(target) => self.seek(target),
            Act::PlayNext(next) => self.play_next(*next),
        }
    }

    pub fn countdown_start(&self) -> Option<f64> {
        let snapshot = self.snapshot();
        countdown_start(&snapshot)
    }

    fn update_countdown(self: &Arc<Self>) {
        let next = {
            let state = self.state.lock().unwrap();
            let Some(start) = countdown_start(&state.snapshot) else {
                return;
            };
            if !self.autoplay_next
                || state.countdown_dismissed
                || state.countdown_task.is_some()
                || state.snapshot.position < start
            {
                return;
            }
            let Some(next) = state.snapshot.next.clone() else {
                return;
            };
            next
        };
        if Self::ask(&self.will_stop_at_end) == Some(true) {
            return;
        }
        let mut state = self.state.lock().unwrap();
        if state.countdown_task.is_some() {
            return;
        }
        let this = self.this.clone();
        let task = self.spawn(async move {
            for remaining in (0..=9).rev() {
                tokio::time::sleep(Duration::from_secs(1)).await;
                let Some(session) = this.upgrade() else {
                    return;
                };
                if session.snapshot().is_paused {
                    continue;
                }
                session.update(|state| state.snapshot.countdown = Some(remaining));
            }
            if let Some(session) = this.upgrade() {
                session.play_next(next);
            }
        });
        state.snapshot.countdown = Some(10);
        state.countdown_task = Some(task);
        drop(state);
        self.observers.notify();
    }

    fn start_reporting(&self) {
        let this = self.this.clone();
        let task = self.spawn(async move {
            loop {
                tokio::time::sleep(Duration::from_secs(10)).await;
                let Some(session) = this.upgrade() else {
                    return;
                };
                session.report_now();
                let snapshot = session.snapshot();
                if let Some(plan) = snapshot
                    .plan
                    .filter(|plan| snapshot.is_paused && plan.method != PlayMethod::DirectPlay)
                    && let Some(id) = plan.play_session_id
                {
                    let client = session.context.client.clone();
                    session.spawn(async move { client.ping(&id).await });
                }
            }
        });
        if let Some(previous) = self.state.lock().unwrap().report_task.replace(task) {
            previous.abort();
        }
    }

    fn report_now(&self) {
        let (plan, position, is_paused, duration, is_local) = {
            let state = self.state.lock().unwrap();
            if !state.started {
                return;
            }
            let Some(plan) = state.snapshot.plan.clone() else {
                return;
            };
            let snapshot = &state.snapshot;
            (
                plan,
                snapshot.position,
                snapshot.is_paused,
                snapshot.duration,
                state.is_local,
            )
        };
        if is_local {
            self.context.outbox.add(&self.item.id, position, duration);
        }
        let report = PlaybackReport::new(&plan, position, is_paused);
        let client = self.context.client.clone();
        self.spawn(async move { client.report_progress(&report).await });
    }
}

fn countdown_start(snapshot: &SessionSnapshot) -> Option<f64> {
    if snapshot.next.is_none() || snapshot.duration <= 60.0 {
        return None;
    }
    match snapshot
        .segments
        .iter()
        .find(|segment| segment.kind == MediaSegmentKind::Outro)
    {
        Some(outro) => Some(outro.start()),
        None => Some(snapshot.duration - 30.0),
    }
}

#[cfg(test)]
mod tests;
