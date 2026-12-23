use std::io;
use std::path::PathBuf;
use std::sync::{Arc, Mutex, Weak};

use jellymc_core::downloads::{DownloadEvents, Downloader};
use jellymc_core::observe::Observers;
use jellymc_core::playback::PlaybackPlan;
use jellymc_core::profiles::PlayerKind;
use jellymc_core::secrets::SecretStore;
use jellymc_core::session::PlayerEngine;
use url::Url;

use crate::to_json;

#[uniffi::export(with_foreign)]
pub trait ChangeListener: Send + Sync {
    fn changed(&self);
}

#[uniffi::export(with_foreign)]
pub trait SecretBridge: Send + Sync {
    fn read(&self, account: String) -> Option<Vec<u8>>;
    fn write(&self, account: String, data: Vec<u8>) -> bool;
    fn delete(&self, account: String);
}

pub(crate) struct Secrets(pub Arc<dyn SecretBridge>);

impl SecretStore for Secrets {
    fn read(&self, account: &str) -> Option<Vec<u8>> {
        self.0.read(account.to_string())
    }

    fn write(&self, account: &str, data: &[u8]) -> io::Result<()> {
        if self.0.write(account.to_string(), data.to_vec()) {
            Ok(())
        } else {
            Err(io::Error::other(format!("the Keychain refused {account}")))
        }
    }

    fn delete(&self, account: &str) -> io::Result<()> {
        self.0.delete(account.to_string());
        Ok(())
    }
}

#[uniffi::export(with_foreign)]
pub trait DownloaderBridge: Send + Sync {
    fn attach(&self, sink: Arc<DownloadSink>);
    fn start(&self, id: String, url: String);
    fn cancel(&self, id: String);
    fn running_ids(&self) -> Vec<String>;
}

#[derive(uniffi::Object)]
pub struct DownloadSink {
    events: Mutex<Option<Weak<dyn DownloadEvents>>>,
}

#[uniffi::export]
impl DownloadSink {
    pub fn progressed(&self, id: String, fraction: f64, bytes: Option<i64>) {
        if let Some(events) = self.events() {
            events.progressed(&id, fraction, bytes);
        }
    }

    pub fn finished(&self, id: String, staged_path: Option<String>, error: Option<String>) {
        let Some(events) = self.events() else {
            return;
        };
        let result = match (staged_path, error) {
            (Some(path), None) => Ok(PathBuf::from(path)),
            (_, error) => Err(error.unwrap_or_else(|| "The download stopped.".into())),
        };
        events.finished(&id, result);
    }
}

impl DownloadSink {
    fn events(&self) -> Option<Arc<dyn DownloadEvents>> {
        self.events.lock().unwrap().as_ref().and_then(Weak::upgrade)
    }
}

pub(crate) struct Downloads(pub Arc<dyn DownloaderBridge>);

impl Downloader for Downloads {
    fn attach(&self, events: Weak<dyn DownloadEvents>) {
        let sink = Arc::new(DownloadSink {
            events: Mutex::new(Some(events)),
        });
        self.0.attach(sink);
    }

    fn start(&self, id: &str, url: &Url) {
        self.0.start(id.to_string(), url.to_string());
    }

    fn cancel(&self, id: &str) {
        self.0.cancel(id.to_string());
    }

    fn running_ids(&self) -> Vec<String> {
        self.0.running_ids()
    }
}

#[uniffi::export(with_foreign)]
pub trait PlayerBridge: Send + Sync {
    fn load(&self, plan_json: String);
    fn play(&self);
    fn pause(&self);
    fn seek(&self, seconds: f64);
    fn set_rate(&self, rate: f64);
    fn select_audio(&self, stream_index: i64, plan_json: String) -> bool;
    fn select_subtitle(&self, stream_index: Option<i64>, plan_json: String) -> bool;
    fn stop(&self);
}

pub(crate) struct Player(pub Arc<dyn PlayerBridge>);

impl PlayerEngine for Player {
    fn kind(&self) -> PlayerKind {
        PlayerKind::AvPlayer
    }

    fn load(&self, plan: &PlaybackPlan) {
        self.0.load(to_json(plan));
    }

    fn play(&self) {
        self.0.play();
    }

    fn pause(&self) {
        self.0.pause();
    }

    fn seek(&self, seconds: f64) {
        self.0.seek(seconds);
    }

    fn set_rate(&self, rate: f64) {
        self.0.set_rate(rate);
    }

    fn select_audio(&self, stream_index: i64, plan: &PlaybackPlan) -> bool {
        self.0.select_audio(stream_index, to_json(plan))
    }

    fn select_subtitle(&self, stream_index: Option<i64>, plan: &PlaybackPlan) -> bool {
        self.0.select_subtitle(stream_index, to_json(plan))
    }

    fn stop(&self) {
        self.0.stop();
    }
}

type Leave = Box<dyn FnOnce() + Send>;

#[derive(uniffi::Object)]
pub struct Subscription {
    leave: Mutex<Option<Leave>>,
}

#[uniffi::export]
impl Subscription {
    pub fn cancel(&self) {
        if let Some(leave) = self.leave.lock().unwrap().take() {
            leave();
        }
    }
}

impl Drop for Subscription {
    fn drop(&mut self) {
        self.cancel();
    }
}

pub(crate) fn subscription<T: Send + Sync + 'static>(
    owner: Arc<T>,
    observers: fn(&T) -> &Observers,
    listener: Arc<dyn ChangeListener>,
) -> Arc<Subscription> {
    let id = observers(&owner).subscribe(move || listener.changed());
    Arc::new(Subscription {
        leave: Mutex::new(Some(Box::new(move || observers(&owner).unsubscribe(id)))),
    })
}
