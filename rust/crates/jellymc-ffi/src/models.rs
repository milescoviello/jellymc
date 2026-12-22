use std::sync::Arc;

use chrono::{DateTime, TimeZone, Utc};
use jellymc_core::app::AppState;
use jellymc_core::browse::{GenresModel, LibraryModel, RecommendedModel};
use jellymc_core::downloads::{DownloadQuality, DownloadStore};
use jellymc_core::home::HomeModel;
use jellymc_core::item::ItemModel;
use jellymc_core::library::Browse;
use jellymc_core::lock::{AppLock, Attempt, LockDelay};
use jellymc_core::models::{BaseItem, RemoteSession};
use jellymc_core::profiles::PlayerKind;
use jellymc_core::remote::RemoteControl;
use jellymc_core::search::SearchModel;
use jellymc_core::sleep_timer::{SleepChoice, SleepTimer};
use serde::Serialize;

use crate::bridges::{ChangeListener, Subscription, subscription};
use crate::{CoreError, from_json, runtime, to_json};

pub(crate) fn epoch(date: DateTime<Utc>) -> f64 {
    date.timestamp_millis() as f64 / 1000.0
}

pub(crate) fn date(seconds: f64) -> DateTime<Utc> {
    Utc.timestamp_millis_opt((seconds * 1000.0).round() as i64)
        .single()
        .unwrap_or_else(Utc::now)
}

#[derive(uniffi::Object)]
pub struct HomeObject {
    pub(crate) app: Arc<AppState>,
}

impl HomeObject {
    fn model(&self) -> &Arc<HomeModel> {
        self.app.home()
    }
}

#[uniffi::export(async_runtime = "tokio")]
impl HomeObject {
    pub fn snapshot_json(&self) -> String {
        to_json(&self.model().snapshot())
    }

    pub fn subscribe(&self, listener: Arc<dyn ChangeListener>) -> Arc<Subscription> {
        subscription(self.model().clone(), |model| model.observers(), listener)
    }

    pub async fn load(&self, force: bool) {
        if let Some(client) = self.app.client() {
            self.model().load(&client, force).await;
        }
    }

    pub fn reset(&self) {
        self.model().reset();
    }

    pub async fn load_home_settings(&self) {
        if let Some(client) = self.app.client() {
            self.model().load_home_settings(&client).await;
        }
    }

    pub async fn set_on_home(&self, library_json: String, shown: bool) -> Result<(), CoreError> {
        let library: BaseItem = from_json(&library_json)?;
        if let Some(client) = self.app.client() {
            self.model().set_on_home(&library, shown, &client).await;
        }
        Ok(())
    }

    pub fn replace(&self, item_json: String) -> Result<(), CoreError> {
        self.model().replace(&from_json(&item_json)?);
        Ok(())
    }

    pub fn offline_rows_json(&self) -> String {
        to_json(&HomeModel::offline_rows(&self.app.downloads().all(), self.app.outbox()))
    }
}

#[derive(uniffi::Object)]
pub struct LibraryObject {
    app: Arc<AppState>,
    model: Arc<LibraryModel>,
}

impl LibraryObject {
    pub(crate) fn new(app: &Arc<AppState>, browse: Browse) -> Arc<Self> {
        let model = LibraryModel::new(browse, &app.paths().cache, runtime().handle().clone());
        Arc::new(Self {
            app: app.clone(),
            model,
        })
    }

    pub(crate) fn for_library(app: &Arc<AppState>, library: &BaseItem) -> Arc<Self> {
        let model = LibraryModel::for_library(library, &app.paths().cache, runtime().handle().clone());
        Arc::new(Self {
            app: app.clone(),
            model,
        })
    }

    pub(crate) fn collections(app: &Arc<AppState>) -> Arc<Self> {
        let model = LibraryModel::collections(&app.paths().cache, runtime().handle().clone());
        Arc::new(Self {
            app: app.clone(),
            model,
        })
    }
}

#[uniffi::export(async_runtime = "tokio")]
impl LibraryObject {
    pub fn title(&self) -> String {
        self.model.title().to_string()
    }

    pub fn browse_json(&self) -> String {
        to_json(&self.model.browse)
    }

    pub fn style(&self) -> String {
        to_json(&self.model.style()).trim_matches('"').to_string()
    }

    pub fn snapshot_json(&self) -> String {
        to_json(&self.model.snapshot())
    }

    pub fn subscribe(&self, listener: Arc<dyn ChangeListener>) -> Arc<Subscription> {
        subscription(self.model.clone(), |model| model.observers(), listener)
    }

    pub fn active_filters(&self) -> i64 {
        self.model.active_filters() as i64
    }

    pub fn set_sort(&self, sort: String) -> Result<(), CoreError> {
        self.model.set_sort(from_json(&to_json(&sort))?);
        Ok(())
    }

    pub fn set_descending(&self, descending: bool) {
        self.model.set_descending(descending);
    }

    pub fn set_narrowing_json(&self, json: String) -> Result<(), CoreError> {
        self.model.set_narrowing(from_json(&json)?);
        Ok(())
    }

    pub fn clear_filters(&self) {
        self.model.clear_filters();
    }

    pub async fn load(&self) {
        if let Some(client) = self.app.client() {
            self.model.load(&client).await;
        }
    }

    pub async fn load_more(&self) {
        self.model.load_more().await;
    }

    pub async fn load_through(&self, index: i64) {
        self.model.load_through(index.max(0) as usize).await;
    }

    pub async fn index_of(&self, letter: String) -> Option<i64> {
        self.model.index_of(&letter).await
    }

    pub async fn shuffled_json(&self, limit: i64) -> String {
        to_json(&self.model.shuffled(limit).await)
    }
}

#[derive(uniffi::Object)]
pub struct ItemObject {
    app: Arc<AppState>,
    model: Arc<ItemModel>,
}

impl ItemObject {
    pub(crate) fn new(app: &Arc<AppState>, id: String, placeholder: Option<BaseItem>) -> Arc<Self> {
        let model = Arc::new(ItemModel::new(
            id,
            placeholder,
            &app.paths().cache,
            app.outbox().clone(),
        ));
        Arc::new(Self {
            app: app.clone(),
            model,
        })
    }
}

#[derive(Serialize)]
#[serde(rename_all = "PascalCase")]
struct ItemView {
    #[serde(flatten)]
    snapshot: jellymc_core::item::ItemSnapshot,
    playable: Option<BaseItem>,
    can_shuffle: bool,
    queue_after_playable: Vec<BaseItem>,
}

#[uniffi::export(async_runtime = "tokio")]
impl ItemObject {
    pub fn snapshot_json(&self) -> String {
        let snapshot = self.model.snapshot();
        to_json(&ItemView {
            playable: snapshot.playable(),
            can_shuffle: snapshot.can_shuffle(),
            queue_after_playable: snapshot.queue_after_playable(),
            snapshot,
        })
    }

    pub fn subscribe(&self, listener: Arc<dyn ChangeListener>) -> Arc<Subscription> {
        subscription(self.model.clone(), |model| model.observers(), listener)
    }

    pub async fn load(&self) {
        if let Some(client) = self.app.client() {
            self.model.load(&client).await;
        }
    }

    pub async fn shuffled_json(&self) -> String {
        to_json(&self.model.shuffled().await)
    }

    pub async fn toggle_played(&self) {
        self.model.toggle_played().await;
    }

    pub async fn toggle_favorite(&self) {
        self.model.toggle_favorite().await;
    }

    pub async fn set_episode_played(&self, episode_json: String, played: bool) -> Result<(), CoreError> {
        let episode: BaseItem = from_json(&episode_json)?;
        self.model.set_episode_played(&episode, played).await;
        Ok(())
    }
}

#[derive(uniffi::Object)]
pub struct RecommendedObject {
    app: Arc<AppState>,
    model: Arc<RecommendedModel>,
}

impl RecommendedObject {
    pub(crate) fn new(app: &Arc<AppState>, library: BaseItem) -> Arc<Self> {
        let model = Arc::new(RecommendedModel::new(
            library,
            &app.paths().cache,
            app.diagnostics().clone(),
        ));
        Arc::new(Self {
            app: app.clone(),
            model,
        })
    }
}

#[uniffi::export(async_runtime = "tokio")]
impl RecommendedObject {
    pub fn snapshot_json(&self) -> String {
        to_json(&self.model.snapshot())
    }

    pub fn subscribe(&self, listener: Arc<dyn ChangeListener>) -> Arc<Subscription> {
        subscription(self.model.clone(), |model| model.observers(), listener)
    }

    pub async fn load(&self, force: bool) {
        if let Some(client) = self.app.client() {
            self.model.load(&client, force).await;
        }
    }
}

#[derive(uniffi::Object)]
pub struct GenresObject {
    app: Arc<AppState>,
    model: Arc<GenresModel>,
}

impl GenresObject {
    pub(crate) fn new(app: &Arc<AppState>, library: BaseItem) -> Arc<Self> {
        Arc::new(Self {
            app: app.clone(),
            model: Arc::new(GenresModel::new(library)),
        })
    }
}

#[uniffi::export(async_runtime = "tokio")]
impl GenresObject {
    pub fn genres_json(&self) -> String {
        to_json(&self.model.genres())
    }

    pub fn subscribe(&self, listener: Arc<dyn ChangeListener>) -> Arc<Subscription> {
        subscription(self.model.clone(), |model| model.observers(), listener)
    }

    pub async fn load(&self) {
        if let Some(client) = self.app.client() {
            self.model.load(&client).await;
        }
    }

    pub fn browse_json(&self, genre_json: String) -> Result<String, CoreError> {
        let genre: BaseItem = from_json(&genre_json)?;
        Ok(to_json(&self.model.browse(&genre)))
    }
}

#[derive(uniffi::Object)]
pub struct SearchObject {
    pub(crate) model: Arc<SearchModel>,
}

#[derive(Serialize)]
#[serde(rename_all = "PascalCase")]
struct SearchView {
    #[serde(flatten)]
    snapshot: jellymc_core::search::SearchSnapshot,
    groups: Vec<jellymc_core::search::SearchGroup>,
}

#[uniffi::export]
impl SearchObject {
    pub fn snapshot_json(&self) -> String {
        let snapshot = self.model.snapshot();
        to_json(&SearchView {
            groups: snapshot.groups(),
            snapshot,
        })
    }

    pub fn subscribe(&self, listener: Arc<dyn ChangeListener>) -> Arc<Subscription> {
        subscription(self.model.clone(), |model| model.observers(), listener)
    }

    pub fn set_query(&self, query: String) {
        self.model.set_query(&query);
    }

    pub fn remember(&self, searched: Option<String>) {
        self.model.remember(searched.as_deref());
    }

    pub fn clear_recent(&self) {
        self.model.clear_recent();
    }
}

#[derive(uniffi::Object)]
pub struct DownloadsObject {
    pub(crate) store: Arc<DownloadStore>,
}

#[uniffi::export(async_runtime = "tokio")]
impl DownloadsObject {
    pub fn records_json(&self) -> String {
        to_json(&self.store.all())
    }

    pub fn subscribe(&self, listener: Arc<dyn ChangeListener>) -> Arc<Subscription> {
        subscription(self.store.clone(), |store| store.observers(), listener)
    }

    pub fn root(&self) -> String {
        self.store.root().to_string_lossy().into_owned()
    }

    pub fn download(&self, item_json: String, quality_json: String) -> Result<(), CoreError> {
        let quality: DownloadQuality = from_json(&quality_json)?;
        self.store.download(from_json(&item_json)?, quality);
        Ok(())
    }

    pub async fn download_for_player(&self, item_json: String) -> Result<(), CoreError> {
        self.store
            .download_for(from_json(&item_json)?, PlayerKind::AvPlayer)
            .await;
        Ok(())
    }

    pub async fn download_all(&self, episodes_json: String) -> Result<(), CoreError> {
        self.store
            .download_all(from_json(&episodes_json)?, PlayerKind::AvPlayer)
            .await;
        Ok(())
    }

    pub fn remove(&self, item_id: String) {
        self.store.remove(&item_id);
    }

    pub fn retry(&self, item_id: String) {
        self.store.retry(&item_id);
    }

    pub fn total_bytes(&self) -> i64 {
        self.store.total_bytes()
    }
}

#[derive(uniffi::Enum)]
pub enum LockAttempt {
    Unlocked,
    Wrong { tries_left: i64 },
    Wait { until: f64 },
}

impl From<Attempt> for LockAttempt {
    fn from(attempt: Attempt) -> Self {
        match attempt {
            Attempt::Unlocked => Self::Unlocked,
            Attempt::Wrong { tries_left } => Self::Wrong { tries_left },
            Attempt::Wait { until } => Self::Wait { until: epoch(until) },
        }
    }
}

#[derive(uniffi::Object)]
pub struct LockObject {
    pub(crate) lock: Arc<AppLock>,
}

#[uniffi::export]
impl LockObject {
    pub fn snapshot_json(&self) -> String {
        to_json(&self.lock.snapshot())
    }

    pub fn subscribe(&self, listener: Arc<dyn ChangeListener>) -> Arc<Subscription> {
        subscription(self.lock.clone(), |lock| lock.observers(), listener)
    }

    pub fn set_pin(&self, pin: String) {
        self.lock.set_pin(&pin);
    }

    pub fn turn_off(&self) {
        self.lock.turn_off();
    }

    pub fn lock_now(&self) {
        self.lock.lock_now();
    }

    pub fn set_delay(&self, seconds: i64) -> Result<(), CoreError> {
        let delay: LockDelay = from_json(&seconds.to_string())?;
        self.lock.set_delay(delay);
        Ok(())
    }

    pub fn attempt(&self, pin: String) -> LockAttempt {
        self.lock.attempt(&pin).into()
    }

    pub fn check(&self, pin: String) -> LockAttempt {
        self.lock.check(&pin).into()
    }

    pub fn wait_until(&self) -> Option<f64> {
        self.lock.wait_until().map(epoch)
    }

    pub fn became_inactive(&self, playing: bool) {
        self.lock.became_inactive(playing);
    }

    pub fn entered_background(&self, playing: bool) {
        self.lock.entered_background(playing);
    }

    pub fn went_away(&self) {
        self.lock.went_away();
    }

    pub fn became_active(&self, playing: bool) {
        self.lock.became_active(playing);
    }
}

#[derive(Serialize)]
#[serde(rename_all = "PascalCase")]
struct RemoteView {
    session: Option<RemoteSession>,
    starting_session: Option<RemoteSession>,
    starting_item: Option<BaseItem>,
    item: Option<BaseItem>,
    device_name: String,
    is_shown: bool,
    duration: f64,
    is_paused: bool,
}

#[derive(uniffi::Object)]
pub struct RemoteObject {
    pub(crate) app: Arc<AppState>,
}

impl RemoteObject {
    fn remote(&self) -> &Arc<RemoteControl> {
        self.app.remote()
    }
}

#[uniffi::export]
impl RemoteObject {
    pub fn snapshot_json(&self) -> String {
        let remote = self.remote();
        let starting = remote.starting();
        to_json(&RemoteView {
            session: remote.session(),
            starting_session: starting.as_ref().map(|(session, _)| session.clone()),
            starting_item: starting.map(|(_, item)| item),
            item: remote.item(),
            device_name: remote.device_name(),
            is_shown: remote.is_shown(),
            duration: remote.duration(),
            is_paused: remote.is_paused(),
        })
    }

    pub fn subscribe(&self, listener: Arc<dyn ChangeListener>) -> Arc<Subscription> {
        subscription(self.remote().clone(), |remote| remote.observers(), listener)
    }

    pub fn is_paused(&self) -> bool {
        self.remote().is_paused()
    }

    pub fn position_at(&self, seconds_since_1970: f64) -> f64 {
        self.remote().position_at(date(seconds_since_1970))
    }

    pub fn set_on_screen(&self, on_screen: bool) {
        self.remote().set_on_screen(on_screen);
    }

    pub fn start(&self) {
        if let Some(client) = self.app.client() {
            self.remote().start(client);
        }
    }

    pub fn stop(&self) {
        self.remote().stop();
    }

    pub fn follow(&self, session_json: String, item_json: String) -> Result<(), CoreError> {
        self.remote().follow(from_json(&session_json)?, from_json(&item_json)?);
        Ok(())
    }

    pub fn toggle_pause(&self) {
        self.remote().toggle_pause();
    }

    pub fn seek(&self, seconds: f64) {
        self.remote().seek(seconds);
    }

    pub fn skip(&self, seconds: f64) {
        self.remote().skip(seconds);
    }

    pub fn next(&self) {
        self.remote().next();
    }

    pub fn stop_playback(&self) {
        self.remote().stop_playback();
    }
}

pub(crate) fn sleep_choice(name: &str) -> SleepChoice {
    match name {
        "fifteen" => SleepChoice::Fifteen,
        "thirty" => SleepChoice::Thirty,
        "fortyFive" => SleepChoice::FortyFive,
        "sixty" => SleepChoice::Sixty,
        "ninety" => SleepChoice::Ninety,
        "endOfItem" => SleepChoice::EndOfItem,
        _ => SleepChoice::Off,
    }
}

pub(crate) fn sleep_choice_name(choice: SleepChoice) -> &'static str {
    match choice {
        SleepChoice::Off => "off",
        SleepChoice::Fifteen => "fifteen",
        SleepChoice::Thirty => "thirty",
        SleepChoice::FortyFive => "fortyFive",
        SleepChoice::Sixty => "sixty",
        SleepChoice::Ninety => "ninety",
        SleepChoice::EndOfItem => "endOfItem",
    }
}

#[uniffi::export(with_foreign)]
pub trait SleepHooks: Send + Sync {
    fn fired(&self);
}

#[derive(uniffi::Object)]
pub struct SleepTimerObject {
    pub(crate) timer: Arc<SleepTimer>,
}

impl SleepTimerObject {
    pub(crate) fn new() -> Arc<Self> {
        Arc::new(Self {
            timer: SleepTimer::new(runtime().handle().clone()),
        })
    }
}

#[uniffi::export]
impl SleepTimerObject {
    pub fn choice(&self) -> String {
        sleep_choice_name(self.timer.choice()).to_string()
    }

    pub fn deadline(&self) -> Option<f64> {
        self.timer.deadline().map(epoch)
    }

    pub fn subscribe(&self, listener: Arc<dyn ChangeListener>) -> Arc<Subscription> {
        subscription(self.timer.clone(), |timer| timer.observers(), listener)
    }

    pub fn on_fire(&self, hooks: Arc<dyn SleepHooks>) {
        self.timer.on_fire(move || hooks.fired());
    }

    pub fn set(&self, choice: String) {
        self.timer.set(sleep_choice(&choice), Utc::now());
    }

    pub fn item_ended(&self) -> bool {
        self.timer.item_ended()
    }
}
