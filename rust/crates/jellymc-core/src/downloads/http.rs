use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::{Mutex, Weak};
use std::time::Duration;

use tokio::io::AsyncWriteExt;
use tokio::runtime::Handle;
use tokio::task::JoinHandle;
use url::Url;
use uuid::Uuid;

use super::{DownloadEvents, Downloader};

pub struct HttpDownloader {
    staging: PathBuf,
    runtime: Handle,
    http: reqwest::Client,
    events: Mutex<Option<Weak<dyn DownloadEvents>>>,
    tasks: Mutex<HashMap<String, JoinHandle<()>>>,
}

impl HttpDownloader {
    pub fn new(staging: PathBuf, runtime: Handle) -> Self {
        let http = reqwest::Client::builder()
            .read_timeout(Duration::from_secs(120))
            .build()
            .expect("the TLS backend loads");
        Self {
            staging,
            runtime,
            http,
            events: Mutex::default(),
            tasks: Mutex::default(),
        }
    }
}

impl Downloader for HttpDownloader {
    fn attach(&self, events: Weak<dyn DownloadEvents>) {
        *self.events.lock().unwrap() = Some(events);
    }

    fn start(&self, id: &str, url: &Url) {
        let Some(events) = self.events.lock().unwrap().clone() else {
            return;
        };
        let staged = self.staging.join(format!(".staging-{id}-{}", Uuid::new_v4()));
        let http = self.http.clone();
        let url = url.clone();
        let task_id = id.to_string();
        let task = self.runtime.spawn(async move {
            let result = fetch(&http, &url, &staged, &task_id, &events).await;
            if result.is_err() {
                let _ = tokio::fs::remove_file(&staged).await;
            }
            if let Some(events) = events.upgrade() {
                events.finished(&task_id, result.map(|()| staged));
            }
        });
        if let Some(previous) = self.tasks.lock().unwrap().insert(id.to_string(), task) {
            previous.abort();
        }
    }

    fn cancel(&self, id: &str) {
        if let Some(task) = self.tasks.lock().unwrap().remove(id) {
            task.abort();
        }
    }

    fn running_ids(&self) -> Vec<String> {
        let mut tasks = self.tasks.lock().unwrap();
        tasks.retain(|_, task| !task.is_finished());
        tasks.keys().cloned().collect()
    }
}

async fn fetch(
    http: &reqwest::Client,
    url: &Url,
    staged: &PathBuf,
    id: &str,
    events: &Weak<dyn DownloadEvents>,
) -> Result<(), String> {
    let mut response = http
        .get(url.clone())
        .send()
        .await
        .map_err(|error| error.without_url().to_string())?;
    let status = response.status().as_u16();
    if !(200..300).contains(&status) {
        return Err(format!("The server answered {status} to the download."));
    }
    let expected = response.content_length().unwrap_or(0);
    if let Some(parent) = staged.parent() {
        tokio::fs::create_dir_all(parent)
            .await
            .map_err(|error| error.to_string())?;
    }
    let mut file = tokio::fs::File::create(staged)
        .await
        .map_err(|error| error.to_string())?;
    let mut written: u64 = 0;
    while let Some(chunk) = response
        .chunk()
        .await
        .map_err(|error| error.without_url().to_string())?
    {
        file.write_all(&chunk).await.map_err(|error| error.to_string())?;
        written += chunk.len() as u64;
        let fraction = if expected > 0 {
            written as f64 / expected as f64
        } else {
            0.0
        };
        if let Some(events) = events.upgrade() {
            events.progressed(id, fraction, Some(written as i64));
        }
    }
    file.flush().await.map_err(|error| error.to_string())?;
    Ok(())
}
