use std::sync::{Arc, Mutex};
use std::time::Duration;

use chrono::Utc;
use tokio::runtime::Handle;
use tokio::task::JoinHandle;

use crate::client::{DeviceIdentity, ErrorKind, JellyfinClient, JellyfinError, Result};
use crate::diagnostics::Diagnostics;
use crate::downloads::{DownloadStore, Downloader};
use crate::home::HomeModel;
use crate::json;
use crate::lock::AppLock;
use crate::models::BaseItem;
use crate::observe::Observers;
use crate::outbox::Outbox;
use crate::paths::Paths;
use crate::preferences::{NetworkKind, PlaybackPreferences, Preferences, Shared};
use crate::realtime::{Realtime, RemoteCommand, RemotePlay, ServerMessage};
use crate::remote::RemoteControl;
use crate::response_cache::ResponseCache;
use crate::search::SearchModel;
use crate::secrets::{self, SecretStore, StoredSession};
use crate::session::{NowPlaying, PlaybackContext};

const FIRST_RETRY_SECONDS: f64 = 15.0;
const LONGEST_RETRY_SECONDS: f64 = 300.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize)]
pub enum Phase {
    Starting,
    SignedOut,
    SignedIn,
}

#[derive(Debug, Clone, PartialEq, serde::Serialize)]
#[serde(rename_all = "PascalCase")]
pub struct AppSnapshot {
    pub phase: Phase,
    pub session: Option<StoredSession>,
    pub is_offline: bool,
    pub preferences: Preferences,
    pub settings_generation: u64,
    pub data_generation: u64,
    pub playlists: Vec<BaseItem>,
}

impl AppSnapshot {
    pub fn server_name(&self) -> String {
        self.session
            .as_ref()
            .and_then(|session| session.server_name.clone())
            .unwrap_or_else(|| "Jellyfin".into())
    }

    pub fn is_administrator(&self) -> bool {
        self.session
            .as_ref()
            .and_then(|session| session.is_administrator)
            .unwrap_or(false)
    }
}

pub struct AppServices {
    pub paths: Paths,
    pub device: DeviceIdentity,
    pub secrets: Arc<dyn SecretStore>,
    pub diagnostics: Arc<Diagnostics>,
    pub downloader: Arc<dyn Downloader>,
}

type Hook<T> = Mutex<Option<Arc<T>>>;
type RemotePlayHook = dyn Fn(BaseItem, RemotePlay) + Send + Sync;
type RemoteMessageHook = dyn Fn(String, String) + Send + Sync;
type RemoteCommandHook = dyn Fn(RemoteCommand) + Send + Sync;

struct Inner {
    snapshot: AppSnapshot,
    client: Option<JellyfinClient>,
    is_reconnecting: bool,
    is_applying_roaming: bool,
    retry_delay: f64,
    retry: Option<JoinHandle<()>>,
    roaming_save: Option<JoinHandle<()>>,
    refresh: Option<JoinHandle<()>>,
}

pub struct AppState {
    services: AppServices,
    runtime: Handle,
    outbox: Arc<Outbox>,
    now_playing: Arc<NowPlaying>,
    realtime: Arc<Realtime>,
    remote: Arc<RemoteControl>,
    lock: Arc<AppLock>,
    downloads: Arc<DownloadStore>,
    home: Arc<HomeModel>,
    search: Arc<SearchModel>,
    inner: Mutex<Inner>,
    observers: Observers,
    on_remote_play: Hook<RemotePlayHook>,
    on_remote_message: Hook<RemoteMessageHook>,
    on_remote_command: Hook<RemoteCommandHook>,
}

impl AppState {
    pub fn new(services: AppServices, runtime: Handle) -> Arc<Self> {
        let preferences = Preferences::load(&services.paths.preferences_file());
        let outbox = Arc::new(Outbox::load(services.paths.root.join("outbox.json")));
        let realtime = Realtime::new(runtime.clone(), services.diagnostics.clone());
        let remote = RemoteControl::new(runtime.clone(), services.diagnostics.clone());
        let lock = Arc::new(AppLock::new(
            services.secrets.clone(),
            services.paths.root.join("app-lock.json"),
        ));
        let downloads = DownloadStore::new(
            services.paths.root.join("downloads"),
            services.downloader.clone(),
            services.diagnostics.clone(),
            runtime.clone(),
        );
        let home = Arc::new(HomeModel::new(&services.paths.cache, services.diagnostics.clone()));
        let search = SearchModel::new(services.paths.root.join("recent-searches.json"), runtime.clone());
        let app = Arc::new(Self {
            home,
            search,
            services,
            runtime,
            outbox,
            now_playing: Arc::new(NowPlaying::default()),
            realtime,
            remote,
            lock,
            downloads,
            on_remote_play: Mutex::default(),
            on_remote_message: Mutex::default(),
            on_remote_command: Mutex::default(),
            inner: Mutex::new(Inner {
                snapshot: AppSnapshot {
                    phase: Phase::Starting,
                    session: None,
                    is_offline: false,
                    preferences,
                    settings_generation: 0,
                    data_generation: 0,
                    playlists: Vec::new(),
                },
                client: None,
                is_reconnecting: false,
                is_applying_roaming: false,
                retry_delay: FIRST_RETRY_SECONDS,
                retry: None,
                roaming_save: None,
                refresh: None,
            }),
            observers: Observers::default(),
        });
        let weak = Arc::downgrade(&app);
        app.realtime.on_message(move |message| {
            if let Some(app) = weak.upgrade() {
                app.handle(message);
            }
        });
        app
    }

    pub fn realtime(&self) -> &Arc<Realtime> {
        &self.realtime
    }

    pub fn remote(&self) -> &Arc<RemoteControl> {
        &self.remote
    }

    pub fn lock(&self) -> &Arc<AppLock> {
        &self.lock
    }

    pub fn downloads(&self) -> &Arc<DownloadStore> {
        &self.downloads
    }

    pub fn home(&self) -> &Arc<HomeModel> {
        &self.home
    }

    pub fn search(&self) -> &Arc<SearchModel> {
        &self.search
    }

    pub fn paths(&self) -> &Paths {
        &self.services.paths
    }

    pub fn runtime(&self) -> &Handle {
        &self.runtime
    }

    pub fn on_remote_play(&self, hook: impl Fn(BaseItem, RemotePlay) + Send + Sync + 'static) {
        *self.on_remote_play.lock().unwrap() = Some(Arc::new(hook));
    }

    pub fn on_remote_message(&self, hook: impl Fn(String, String) + Send + Sync + 'static) {
        *self.on_remote_message.lock().unwrap() = Some(Arc::new(hook));
    }

    pub fn on_remote_command(&self, hook: impl Fn(RemoteCommand) + Send + Sync + 'static) {
        *self.on_remote_command.lock().unwrap() = Some(Arc::new(hook));
    }

    pub fn device(&self) -> &DeviceIdentity {
        &self.services.device
    }

    pub fn diagnostics(&self) -> &Arc<Diagnostics> {
        &self.services.diagnostics
    }

    pub fn outbox(&self) -> &Arc<Outbox> {
        &self.outbox
    }

    pub fn now_playing(&self) -> &Arc<NowPlaying> {
        &self.now_playing
    }

    pub fn playback_context(&self) -> Option<PlaybackContext> {
        Some(PlaybackContext {
            client: self.client()?,
            outbox: self.outbox.clone(),
            diagnostics: self.services.diagnostics.clone(),
            runtime: self.runtime.clone(),
            now_playing: self.now_playing.clone(),
        })
    }

    pub fn snapshot(&self) -> AppSnapshot {
        self.inner.lock().unwrap().snapshot.clone()
    }

    pub fn client(&self) -> Option<JellyfinClient> {
        self.inner.lock().unwrap().client.clone()
    }

    pub fn observers(&self) -> &Observers {
        &self.observers
    }

    pub fn subscribe(&self, listener: impl Fn() + Send + Sync + 'static) -> u64 {
        self.observers.subscribe(listener)
    }

    pub fn unsubscribe(&self, id: u64) {
        self.observers.unsubscribe(id);
    }

    fn change(&self, update: impl FnOnce(&mut Inner)) {
        update(&mut self.inner.lock().unwrap());
        self.observers.notify();
    }

    fn record(&self, category: &str, message: &str) {
        self.services.diagnostics.record(category, message);
    }

    pub async fn restore(self: &Arc<Self>) {
        let stored = secrets::load_session(self.services.secrets.as_ref());
        let Some(stored) = stored.filter(|session| !session.addresses.is_empty()) else {
            self.change(|inner| inner.snapshot.phase = Phase::SignedOut);
            return;
        };
        let client = JellyfinClient::new(stored.addresses[0].clone(), self.services.device.clone())
            .signed_in(stored.token.clone(), stored.user_id.clone());
        self.change(|inner| {
            inner.snapshot.session = Some(stored);
            inner.client = Some(client);
            inner.snapshot.phase = Phase::SignedIn;
        });
        self.reconnect().await;
    }

    pub async fn reconnect(self: &Arc<Self>) {
        let stored = {
            let mut inner = self.inner.lock().unwrap();
            let Some(stored) = inner.snapshot.session.clone() else {
                return;
            };
            if inner.is_reconnecting {
                return;
            }
            inner.is_reconnecting = true;
            if let Some(retry) = inner.retry.take() {
                retry.abort();
            }
            stored
        };
        self.try_addresses(stored).await;
        self.inner.lock().unwrap().is_reconnecting = false;
    }

    async fn try_addresses(self: &Arc<Self>, mut stored: StoredSession) {
        for address in stored.addresses.clone() {
            let probe = JellyfinClient::new(address.clone(), self.services.device.clone());
            let Ok(info) = probe.public_info().await else {
                continue;
            };
            if info.id.as_deref() != Some(stored.server_id.as_str()) {
                continue;
            }
            stored.addresses.retain(|existing| *existing != address);
            stored.addresses.insert(0, address.clone());
            stored.server_version = info.version.clone();
            if info.server_name.is_some() {
                stored.server_name = info.server_name.clone();
            }
            let client = probe.signed_in(stored.token.clone(), stored.user_id.clone());
            match client.current_user().await {
                Ok(user) => {
                    stored.user_name = user.name;
                    stored.user_image_tag = user.primary_image_tag;
                    stored.is_administrator = user.policy.and_then(|policy| policy.is_administrator);
                }
                Err(error) if error.is_unauthorized() => {
                    self.record("session", "token refused; signing out");
                    self.inner.lock().unwrap().is_reconnecting = false;
                    self.sign_out(false).await;
                    return;
                }
                Err(_) => {}
            }
            self.persist(&stored);
            let was_offline = self.snapshot().is_offline;
            self.change(|inner| {
                inner.client = Some(client.clone());
                inner.snapshot.session = Some(stored);
                inner.retry_delay = FIRST_RETRY_SECONDS;
            });
            self.record(
                "session",
                &format!(
                    "connected to {} {} at {address}",
                    info.server_name.as_deref().unwrap_or("server"),
                    info.version.as_deref().unwrap_or("")
                ),
            );
            self.connected(client.clone()).await;
            if was_offline {
                let home = self.home.clone();
                self.runtime.spawn(async move { home.load(&client, true).await });
            }
            return;
        }
        self.realtime.disconnect();
        let delay = {
            let mut inner = self.inner.lock().unwrap();
            inner.snapshot.is_offline = true;
            inner.retry_delay
        };
        self.observers.notify();
        self.record(
            "session",
            &format!("no address answered; offline, trying again in {} s", delay as i64),
        );
        self.schedule_retry();
    }

    fn schedule_retry(self: &Arc<Self>) {
        let mut inner = self.inner.lock().unwrap();
        let delay = inner.retry_delay;
        inner.retry_delay = (inner.retry_delay * 2.0).min(LONGEST_RETRY_SECONDS);
        let app = Arc::downgrade(self);
        inner.retry = Some(self.runtime.spawn(async move {
            tokio::time::sleep(Duration::from_secs_f64(delay)).await;
            if let Some(app) = app.upgrade()
                && app.snapshot().is_offline
            {
                Box::pin(app.reconnect()).await;
            }
        }));
    }

    pub async fn sign_in(self: &Arc<Self>, address: &str, username: &str, password: &str) -> Result<()> {
        let candidates = JellyfinClient::candidates(address);
        if candidates.is_empty() {
            return Err(JellyfinError::new(
                ErrorKind::BadUrl,
                "Enter the server's address, like 172.16.0.10 or jellyfin.example.com.",
            ));
        }
        let mut last_error = JellyfinError::new(ErrorKind::Transport, "No server answered at that address.");
        for url in candidates {
            let probe = JellyfinClient::new(url.clone(), self.services.device.clone());
            let info = match probe.public_info().await {
                Ok(info) => info,
                Err(error) => {
                    last_error = error;
                    continue;
                }
            };
            let result = probe.authenticate(username, password).await?;
            let stored = StoredSession {
                addresses: vec![url],
                server_id: info.id.clone().or(result.server_id.clone()).unwrap_or_default(),
                server_name: info.server_name.clone(),
                server_version: info.version.clone(),
                user_id: result.user.id.clone(),
                user_name: result.user.name.clone(),
                user_image_tag: result.user.primary_image_tag.clone(),
                is_administrator: result.user.policy.as_ref().and_then(|policy| policy.is_administrator),
                token: result.access_token.clone(),
            };
            self.persist(&stored);
            let client = probe.signed_in(result.access_token, result.user.id);
            self.change(|inner| {
                inner.snapshot.session = Some(stored);
                inner.client = Some(client.clone());
                inner.snapshot.phase = Phase::SignedIn;
            });
            self.record(
                "session",
                &format!(
                    "signed in to {} {} as {username}",
                    info.server_name.as_deref().unwrap_or("server"),
                    info.version.as_deref().unwrap_or("")
                ),
            );
            self.connected(client).await;
            return Ok(());
        }
        Err(last_error)
    }

    pub async fn unlock_with_password(self: &Arc<Self>, password: &str) -> Result<()> {
        let (Some(mut stored), Some(client)) = (self.snapshot().session, self.client()) else {
            return Err(JellyfinError::new(ErrorKind::Http(401), "Not signed in."));
        };
        let probe = JellyfinClient::new(client.base_url.clone(), self.services.device.clone());
        let result = probe
            .authenticate(stored.user_name.as_deref().unwrap_or_default(), password)
            .await?;
        if result.user.id != stored.user_id {
            return Err(JellyfinError::new(
                ErrorKind::Http(401),
                "That password is for a different account.",
            ));
        }
        stored.token = result.access_token.clone();
        self.persist(&stored);
        let signed_in = probe.signed_in(result.access_token, result.user.id);
        self.change(|inner| {
            inner.snapshot.session = Some(stored);
            inner.client = Some(signed_in.clone());
        });
        self.lock.turn_off();
        self.record("session", "PIN reset with the account's password");
        self.connected(signed_in).await;
        Ok(())
    }

    pub async fn add_address(&self, text: &str) -> Result<()> {
        let Some(mut stored) = self.snapshot().session else {
            return Ok(());
        };
        for url in JellyfinClient::candidates(text) {
            let Ok(info) = JellyfinClient::new(url.clone(), self.services.device.clone())
                .public_info()
                .await
            else {
                continue;
            };
            if info.id.as_deref() != Some(stored.server_id.as_str()) {
                return Err(JellyfinError::new(
                    ErrorKind::NotJellyfin,
                    "That address is a different Jellyfin server.",
                ));
            }
            if !stored.addresses.contains(&url) {
                stored.addresses.push(url);
            }
            self.persist(&stored);
            self.change(|inner| inner.snapshot.session = Some(stored));
            return Ok(());
        }
        Err(JellyfinError::new(
            ErrorKind::Transport,
            "Nothing answered at that address.",
        ))
    }

    pub fn remove_address(&self, address: &str) {
        let Some(mut stored) = self.snapshot().session else {
            return;
        };
        if stored.addresses.len() <= 1 {
            return;
        }
        stored.addresses.retain(|existing| existing != address);
        self.persist(&stored);
        self.change(|inner| inner.snapshot.session = Some(stored));
    }

    pub async fn sign_out(&self, tell_server: bool) {
        if tell_server && let Some(client) = self.client() {
            client.logout().await;
        }
        self.realtime.disconnect();
        self.search.set_client(None);
        if let Err(error) = secrets::clear_session(self.services.secrets.as_ref()) {
            self.record("session", &format!("could not forget the session: {error}"));
        }
        if let Err(error) = ResponseCache::new(&self.services.paths.cache).clear() {
            self.record("session", &format!("could not clear the cache: {error}"));
        }
        self.change(|inner| {
            if let Some(retry) = inner.retry.take() {
                retry.abort();
            }
            inner.snapshot.is_offline = false;
            inner.snapshot.session = None;
            inner.client = None;
            inner.snapshot.phase = Phase::SignedOut;
        });
        self.home.reset();
    }

    async fn connected(self: &Arc<Self>, client: JellyfinClient) {
        self.change(|inner| inner.snapshot.is_offline = false);
        let app = self.clone();
        self.runtime.spawn(async move { app.load_playlists().await });
        let app = self.clone();
        let roaming = client.clone();
        self.runtime
            .spawn(async move { app.pull_roaming_settings(&roaming).await });
        self.search.set_client(Some(client.clone()));
        self.downloads.connect(Some(client.clone()));
        self.realtime.connect(client.clone());
        self.outbox.flush(&client, &self.services.diagnostics).await;
        client
            .register_capabilities(&["Video".to_string()], &remote_commands())
            .await;
    }

    fn persist(&self, session: &StoredSession) {
        if let Err(error) = secrets::save_session(self.services.secrets.as_ref(), session) {
            self.record("session", &format!("could not keep the session: {error}"));
        }
    }

    pub fn set_preferences(self: &Arc<Self>, preferences: Preferences) {
        let (old, applying) = {
            let inner = self.inner.lock().unwrap();
            (inner.snapshot.preferences.clone(), inner.is_applying_roaming)
        };
        if old == preferences {
            return;
        }
        if let Err(error) = preferences.save(&self.services.paths.preferences_file()) {
            self.record("settings", &format!("could not save the settings: {error}"));
        }
        let shared_changed = preferences.shared() != old.shared();
        self.change(|inner| inner.snapshot.preferences = preferences);
        if shared_changed && !applying {
            self.schedule_roaming_save();
        }
    }

    async fn pull_roaming_settings(self: &Arc<Self>, client: &JellyfinClient) {
        let outcome = match client.roaming_settings().await {
            Ok(Some(text)) => match serde_json::from_str::<Shared>(&text) {
                Ok(shared) => {
                    self.take_roaming(shared);
                    Ok(())
                }
                Err(_) => self.push_roaming(client).await,
            },
            Ok(None) => self.push_roaming(client).await,
            Err(error) => Err(error),
        };
        if let Err(error) = outcome {
            self.record("settings", &format!("could not sync settings: {error}"));
        }
    }

    fn take_roaming(self: &Arc<Self>, shared: Shared) {
        let mut preferences = self.snapshot().preferences;
        if preferences.shared() == shared {
            return;
        }
        preferences.set_shared(shared);
        self.inner.lock().unwrap().is_applying_roaming = true;
        self.set_preferences(preferences);
        self.change(|inner| {
            inner.is_applying_roaming = false;
            inner.snapshot.settings_generation += 1;
        });
        self.record("settings", "took the settings from the server");
    }

    async fn push_roaming(&self, client: &JellyfinClient) -> Result<()> {
        let shared = self.snapshot().preferences.shared();
        let text = serde_json::to_string(&shared)
            .map_err(|error| JellyfinError::new(ErrorKind::Decoding, error.to_string()))?;
        client.save_roaming_settings(&text).await
    }

    fn schedule_roaming_save(self: &Arc<Self>) {
        let app = Arc::downgrade(self);
        let task = self.runtime.spawn(async move {
            tokio::time::sleep(Duration::from_secs(1)).await;
            let Some(app) = app.upgrade() else {
                return;
            };
            let Some(client) = app.client() else {
                return;
            };
            if let Err(error) = app.push_roaming(&client).await {
                app.record("settings", &format!("could not save settings to the server: {error}"));
            }
        });
        if let Some(previous) = self.inner.lock().unwrap().roaming_save.replace(task) {
            previous.abort();
        }
    }

    pub async fn set_played(&self, item: &BaseItem, played: bool) {
        let Some(client) = self.client() else {
            return;
        };
        let _ = client.set_played(played, &item.id).await;
        self.changed_here().await;
    }

    pub async fn remove_from_continue_watching(&self, item: &BaseItem) {
        let Some(client) = self.client() else {
            return;
        };
        let last_played = item
            .user_data
            .as_ref()
            .and_then(|data| data.last_played_date)
            .unwrap_or_else(Utc::now);
        let _ = client
            .set_position(0.0, Some(item.is_played()), last_played, &item.id)
            .await;
        self.changed_here().await;
    }

    pub async fn load_playlists(&self) {
        let Some(client) = self.client() else {
            return;
        };
        if let Ok(found) = client.playlists().await {
            self.change(|inner| inner.snapshot.playlists = found);
        }
    }

    pub async fn add_to_playlist(&self, item: &BaseItem, playlist: &BaseItem) {
        let Some(client) = self.client() else {
            return;
        };
        let _ = client
            .add_to_playlist(&playlist.id, std::slice::from_ref(&item.id))
            .await;
        self.record("playlists", &format!("added {} to {}", item.title(), playlist.title()));
        self.change(|inner| inner.snapshot.data_generation += 1);
    }

    pub async fn new_playlist(&self, name: &str, item: &BaseItem) {
        let Some(client) = self.client() else {
            return;
        };
        if name.trim().is_empty() {
            return;
        }
        let _ = client.create_playlist(name, std::slice::from_ref(&item.id)).await;
        self.load_playlists().await;
        self.changed_here().await;
    }

    async fn changed_here(&self) {
        if let Some(client) = self.client() {
            self.home.load(&client, true).await;
        }
        self.change(|inner| inner.snapshot.data_generation += 1);
    }

    pub async fn playback_ended(&self) {
        tokio::time::sleep(Duration::from_millis(1500)).await;
        self.changed_here().await;
    }

    pub fn playback_preferences(&self, network: NetworkKind) -> PlaybackPreferences {
        let preferences = self.snapshot().preferences;
        if network == NetworkKind::Cellular {
            return preferences.remote_playback;
        }
        match self.client().and_then(|client| client.host()) {
            Some(host) if !is_local(&host) => preferences.remote_playback,
            _ => preferences.local_playback,
        }
    }
}

impl AppState {
    fn handle(self: &Arc<Self>, message: ServerMessage) {
        let session = self.now_playing.current();
        match message {
            ServerMessage::UserDataChanged(changes) => {
                let playing = session.as_ref().map(|session| session.item().id.clone());
                if changes.iter().any(|change| Some(&change.item_id) != playing.as_ref()) {
                    self.schedule_refresh();
                }
            }
            ServerMessage::LibraryChanged => self.schedule_refresh(),
            ServerMessage::Play(request) => self.remote_play(request),
            ServerMessage::Playstate(request) => {
                let Some(session) = session else {
                    return;
                };
                match request.command.as_str() {
                    "Stop" => session.end(),
                    "Pause" => session.set_paused(true),
                    "Unpause" => session.set_paused(false),
                    "PlayPause" => session.toggle_pause(),
                    "Seek" => {
                        if let Some(ticks) = request.seek_position_ticks {
                            session.seek(json::seconds(ticks));
                        }
                    }
                    "Rewind" => session.skip(-10.0),
                    "FastForward" => session.skip(30.0),
                    "NextTrack" => {
                        if let Some(next) = session.snapshot().next {
                            session.play_next(next);
                        }
                    }
                    "PreviousTrack" => session.seek(0.0),
                    _ => {}
                }
            }
            ServerMessage::Command(command) => {
                let index = command.argument("Index").and_then(|index| index.parse::<i64>().ok());
                match command.name.as_str() {
                    "SetAudioStreamIndex" => {
                        if let (Some(session), Some(index)) = (session, index) {
                            session.select_audio(index);
                        }
                    }
                    "SetSubtitleStreamIndex" => {
                        if let (Some(session), Some(index)) = (session, index) {
                            session.select_subtitle((index >= 0).then_some(index));
                        }
                    }
                    "DisplayMessage" => {
                        let hook = self.on_remote_message.lock().unwrap().clone();
                        if let Some(hook) = hook {
                            hook(
                                command.argument("Header").unwrap_or_default(),
                                command.argument("Text").unwrap_or_default(),
                            );
                        }
                    }
                    _ => {
                        let hook = self.on_remote_command.lock().unwrap().clone();
                        if let Some(hook) = hook {
                            hook(command);
                        }
                    }
                }
            }
            ServerMessage::ForceKeepAlive { .. } | ServerMessage::Other(_) => {}
        }
    }

    fn remote_play(self: &Arc<Self>, request: RemotePlay) {
        let wanted = request
            .play_command
            .as_deref()
            .is_none_or(|command| ["PlayNow", "PlayNext", "PlayLast"].contains(&command));
        let (Some(id), Some(client)) = (request.item_id(), self.client()) else {
            return;
        };
        if !wanted {
            return;
        }
        let app = self.clone();
        self.runtime.spawn(async move {
            let Ok(item) = client.item(&id).await else {
                return;
            };
            app.record("realtime", &format!("asked to play {}", item.title()));
            let hook = app.on_remote_play.lock().unwrap().clone();
            if let Some(hook) = hook {
                hook(item, request);
            }
        });
    }

    fn schedule_refresh(self: &Arc<Self>) {
        let app = Arc::downgrade(self);
        let task = self.runtime.spawn(async move {
            tokio::time::sleep(Duration::from_secs(2)).await;
            let Some(app) = app.upgrade() else {
                return;
            };
            if app.now_playing.current().is_some() || app.client().is_none() {
                return;
            }
            app.record("realtime", "changed on the server; reloading");
            app.changed_here().await;
        });
        if let Some(previous) = self.inner.lock().unwrap().refresh.replace(task) {
            previous.abort();
        }
    }
}

pub fn remote_commands() -> Vec<String> {
    let mut commands = vec![
        "Play",
        "PlayState",
        "SetAudioStreamIndex",
        "SetSubtitleStreamIndex",
        "DisplayMessage",
    ];
    if !cfg!(target_os = "ios") {
        commands.extend([
            "VolumeUp",
            "VolumeDown",
            "SetVolume",
            "Mute",
            "Unmute",
            "ToggleMute",
            "ToggleFullscreen",
            "TakeScreenshot",
        ]);
    }
    commands.into_iter().map(str::to_string).collect()
}

pub fn is_local(host: &str) -> bool {
    if host == "localhost" || host.ends_with(".local") || host.ends_with(".lan") || !host.contains('.') {
        return true;
    }
    let parts: Vec<i64> = host.split('.').filter_map(|part| part.parse().ok()).collect();
    match parts[..] {
        [first, second, _, _] => is_private_range(first, second),
        _ => false,
    }
}

fn is_private_range(first: i64, second: i64) -> bool {
    matches!(
        (first, second),
        (10, _) | (127, _) | (192, 168) | (169, 254) | (172, 16..=31)
    )
}

#[cfg(test)]
mod tests;
