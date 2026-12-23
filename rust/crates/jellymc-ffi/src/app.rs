use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use jellymc_core::app::{AppServices, AppState};
use jellymc_core::client::{DeviceIdentity, JellyfinClient};
use jellymc_core::device_info;
use jellymc_core::diagnostics::LogUploader;
use jellymc_core::models::BaseItem;
use jellymc_core::paths::Paths;
use jellymc_core::preferences::{NetworkKind, Preferences};
use jellymc_core::realtime::{RemoteCommand, RemotePlay};

use crate::bridges::{ChangeListener, DownloaderBridge, Downloads, SecretBridge, Secrets, Subscription, subscription};
use crate::models::{
    DownloadsObject, GenresObject, HomeObject, ItemObject, LibraryObject, LockObject, RecommendedObject, RemoteObject,
    SearchObject, SleepTimerObject,
};
use crate::session::{CoreSession, SessionHooks};
use crate::{CoreError, PlayerBridge, from_json, runtime, to_json};

#[derive(uniffi::Record)]
pub struct AppSetup {
    pub root: String,
    pub cache: String,
    pub device_name: String,
    pub version: String,
    pub legacy_device_id: Option<String>,
    pub legacy_preferences: Option<Vec<u8>>,
}

#[uniffi::export(with_foreign)]
pub trait RemoteHooks: Send + Sync {
    fn play(&self, item_json: String, request_json: String);
    fn message(&self, header: String, text: String);
    fn command(&self, command_json: String);
}

#[derive(uniffi::Object)]
pub struct CoreClient {
    pub(crate) client: JellyfinClient,
}

#[derive(uniffi::Object)]
pub struct CoreApp {
    pub(crate) app: Arc<AppState>,
    uploader: LogUploader,
    remote_hooks: Mutex<Option<Arc<dyn RemoteHooks>>>,
}

fn network(kind: &str) -> NetworkKind {
    match kind {
        "cellular" => NetworkKind::Cellular,
        "offline" => NetworkKind::Offline,
        _ => NetworkKind::Wifi,
    }
}

fn prepare(setup: &AppSetup, paths: &Paths) -> String {
    let _ = paths.bootstrap();
    let device_file = paths.root.join("device-id");
    let legacy = setup
        .legacy_device_id
        .as_ref()
        .map(|legacy| legacy.trim())
        .filter(|legacy| !legacy.is_empty());
    if !device_file.exists()
        && let Some(legacy) = legacy
    {
        let _ = std::fs::write(&device_file, legacy);
    }
    let preferences_file = paths.preferences_file();
    if !preferences_file.exists()
        && let Some(legacy) = &setup.legacy_preferences
    {
        let _ = Preferences::load_with_legacy(&preferences_file, Some(legacy)).save(&preferences_file);
    }
    device_info::device_id(&device_file)
        .unwrap_or_else(|_| legacy.map_or_else(|| uuid::Uuid::new_v4().to_string(), str::to_string))
}

#[uniffi::export(async_runtime = "tokio")]
impl CoreApp {
    #[uniffi::constructor]
    pub fn new(setup: AppSetup, secrets: Arc<dyn SecretBridge>, downloader: Arc<dyn DownloaderBridge>) -> Arc<Self> {
        let paths = Paths::new(PathBuf::from(&setup.root), PathBuf::from(&setup.cache));
        let device_id = prepare(&setup, &paths);
        let services = AppServices {
            device: DeviceIdentity::new(setup.device_name.clone(), device_id, setup.version.clone()),
            secrets: Arc::new(Secrets(secrets)),
            diagnostics: crate::helpers::diagnostics().clone(),
            downloader: Arc::new(Downloads(downloader)),
            paths,
        };
        let app = AppState::new(services, runtime().handle().clone());
        let core = Arc::new(Self {
            app,
            uploader: LogUploader::new(),
            remote_hooks: Mutex::default(),
        });
        let hooks = Arc::downgrade(&core);
        core.app.on_remote_play(move |item: BaseItem, request: RemotePlay| {
            if let Some(hooks) = hooks
                .upgrade()
                .and_then(|core| core.remote_hooks.lock().unwrap().clone())
            {
                hooks.play(to_json(&item), to_json(&request));
            }
        });
        let hooks = Arc::downgrade(&core);
        core.app.on_remote_message(move |header, text| {
            if let Some(hooks) = hooks
                .upgrade()
                .and_then(|core| core.remote_hooks.lock().unwrap().clone())
            {
                hooks.message(header, text);
            }
        });
        let hooks = Arc::downgrade(&core);
        core.app.on_remote_command(move |command: RemoteCommand| {
            if let Some(hooks) = hooks
                .upgrade()
                .and_then(|core| core.remote_hooks.lock().unwrap().clone())
            {
                hooks.command(to_json(&command));
            }
        });
        core
    }

    pub fn device_id(&self) -> String {
        self.app.device().device_id.clone()
    }

    pub fn snapshot_json(&self) -> String {
        to_json(&self.app.snapshot())
    }

    pub fn subscribe(&self, listener: Arc<dyn ChangeListener>) -> Arc<Subscription> {
        subscription(self.app.clone(), |app| app.observers(), listener)
    }

    pub fn set_remote_hooks(&self, hooks: Arc<dyn RemoteHooks>) {
        *self.remote_hooks.lock().unwrap() = Some(hooks);
    }

    pub fn client(&self) -> Option<Arc<CoreClient>> {
        self.app.client().map(|client| Arc::new(CoreClient { client }))
    }

    pub async fn restore(&self) {
        self.app.restore().await;
    }

    pub async fn reconnect(&self) {
        self.app.reconnect().await;
    }

    pub async fn sign_in(&self, address: String, username: String, password: String) -> Result<(), CoreError> {
        Ok(self.app.sign_in(&address, &username, &password).await?)
    }

    pub async fn unlock_with_password(&self, password: String) -> Result<(), CoreError> {
        Ok(self.app.unlock_with_password(&password).await?)
    }

    pub async fn add_address(&self, text: String) -> Result<(), CoreError> {
        Ok(self.app.add_address(&text).await?)
    }

    pub fn remove_address(&self, address: String) {
        self.app.remove_address(&address);
    }

    pub async fn sign_out(&self, tell_server: bool) {
        self.app.sign_out(tell_server).await;
    }

    pub fn set_preferences_json(&self, json: String) -> Result<(), CoreError> {
        self.app.set_preferences(from_json(&json)?);
        Ok(())
    }

    pub fn playback_preferences_json(&self, network_kind: String) -> String {
        to_json(&self.app.playback_preferences(network(&network_kind)))
    }

    pub async fn set_played(&self, item_json: String, played: bool) -> Result<(), CoreError> {
        let item: BaseItem = from_json(&item_json)?;
        self.app.set_played(&item, played).await;
        Ok(())
    }

    pub async fn remove_from_continue_watching(&self, item_json: String) -> Result<(), CoreError> {
        let item: BaseItem = from_json(&item_json)?;
        self.app.remove_from_continue_watching(&item).await;
        Ok(())
    }

    pub async fn load_playlists(&self) {
        self.app.load_playlists().await;
    }

    pub async fn add_to_playlist(&self, item_json: String, playlist_json: String) -> Result<(), CoreError> {
        let (item, playlist): (BaseItem, BaseItem) = (from_json(&item_json)?, from_json(&playlist_json)?);
        self.app.add_to_playlist(&item, &playlist).await;
        Ok(())
    }

    pub async fn new_playlist(&self, name: String, item_json: String) -> Result<(), CoreError> {
        let item: BaseItem = from_json(&item_json)?;
        self.app.new_playlist(&name, &item).await;
        Ok(())
    }

    pub async fn playback_ended(&self) {
        self.app.playback_ended().await;
    }

    pub async fn send_unsent_log(&self, reason: String, header: String) -> bool {
        let Some(client) = self.app.client() else {
            return false;
        };
        self.uploader
            .send(&reason, &header, &client, self.app.diagnostics())
            .await
    }

    pub fn home(&self) -> Arc<HomeObject> {
        Arc::new(HomeObject { app: self.app.clone() })
    }

    pub fn search(&self) -> Arc<SearchObject> {
        Arc::new(SearchObject {
            model: self.app.search().clone(),
        })
    }

    pub fn downloads(&self) -> Arc<DownloadsObject> {
        Arc::new(DownloadsObject {
            store: self.app.downloads().clone(),
        })
    }

    pub fn lock(&self) -> Arc<LockObject> {
        Arc::new(LockObject {
            lock: self.app.lock().clone(),
        })
    }

    pub fn remote(&self) -> Arc<RemoteObject> {
        Arc::new(RemoteObject { app: self.app.clone() })
    }

    pub fn library(&self, browse_json: String) -> Result<Arc<LibraryObject>, CoreError> {
        Ok(LibraryObject::new(&self.app, from_json(&browse_json)?))
    }

    pub fn library_for(&self, library_json: String) -> Result<Arc<LibraryObject>, CoreError> {
        let library: BaseItem = from_json(&library_json)?;
        Ok(LibraryObject::for_library(&self.app, &library))
    }

    pub fn collections(&self) -> Arc<LibraryObject> {
        LibraryObject::collections(&self.app)
    }

    pub fn item(&self, id: String, placeholder_json: Option<String>) -> Result<Arc<ItemObject>, CoreError> {
        let placeholder = placeholder_json.as_deref().map(from_json::<BaseItem>).transpose()?;
        Ok(ItemObject::new(&self.app, id, placeholder))
    }

    pub fn recommended(&self, library_json: String) -> Result<Arc<RecommendedObject>, CoreError> {
        Ok(RecommendedObject::new(&self.app, from_json(&library_json)?))
    }

    pub fn genres(&self, library_json: String) -> Result<Arc<GenresObject>, CoreError> {
        Ok(GenresObject::new(&self.app, from_json(&library_json)?))
    }

    pub fn sleep_timer(&self) -> Arc<SleepTimerObject> {
        SleepTimerObject::new()
    }

    pub fn session(
        &self,
        item_json: String,
        preferences_json: String,
        continuing_json: String,
        player: Arc<dyn PlayerBridge>,
        hooks: Arc<dyn SessionHooks>,
        sleep_timer: Arc<SleepTimerObject>,
    ) -> Result<Arc<CoreSession>, CoreError> {
        CoreSession::new(
            &self.app,
            &item_json,
            &preferences_json,
            &continuing_json,
            player,
            hooks,
            sleep_timer,
        )
    }

    pub fn is_playing(&self) -> bool {
        self.app.now_playing().current().is_some()
    }

    pub fn local_plan_json(&self, item_id: String, start: f64) -> Option<String> {
        self.app
            .downloads()
            .local_plan(&item_id, start)
            .map(|plan| to_json(&plan))
    }
}
