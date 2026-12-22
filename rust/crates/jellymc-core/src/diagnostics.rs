use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, OnceLock};

use chrono::{DateTime, Utc};
use regex::Regex;
use uuid::Uuid;

use crate::client::{JellyfinClient, JellyfinError};
use crate::paths::write_atomic;

const ENTRY_LIMIT: usize = 400;
const PENDING_LIMIT: usize = 1_000_000;

#[derive(Debug, Clone, PartialEq)]
pub struct Entry {
    pub id: Uuid,
    pub date: DateTime<Utc>,
    pub category: String,
    pub message: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Unsent {
    pub text: String,
    pub bytes: usize,
}

struct State {
    entries: Vec<Entry>,
    pending_file: Option<PathBuf>,
}

pub struct Diagnostics {
    state: Mutex<State>,
}

impl Default for Diagnostics {
    fn default() -> Self {
        Self::new()
    }
}

impl Diagnostics {
    pub fn new() -> Self {
        Self {
            state: Mutex::new(State {
                entries: Vec::new(),
                pending_file: None,
            }),
        }
    }

    pub fn persist(&self, directory: &Path) -> io::Result<()> {
        fs::create_dir_all(directory)?;
        self.state.lock().unwrap().pending_file = Some(directory.join("diagnostics-unsent.log"));
        Ok(())
    }

    pub fn record(&self, category: &str, message: &str) {
        let entry = Entry {
            id: Uuid::new_v4(),
            date: Utc::now(),
            category: category.to_string(),
            message: scrub(message),
        };
        let line = Self::line(&entry);
        let mut state = self.state.lock().unwrap();
        state.entries.push(entry.clone());
        if state.entries.len() > ENTRY_LIMIT {
            let remove = state.entries.len() - ENTRY_LIMIT;
            state.entries.drain(..remove);
        }
        if let Some(path) = state.pending_file.clone() {
            append_line(&path, &line);
            trim_if_large(&path);
        }
        #[cfg(target_os = "linux")]
        eprintln!("[{category}] {}", entry.message);
    }

    pub fn text(&self) -> String {
        self.state
            .lock()
            .unwrap()
            .entries
            .iter()
            .map(Self::line)
            .collect::<Vec<_>>()
            .join("\n")
    }

    pub fn unsent(&self) -> Option<Unsent> {
        let path = self.state.lock().unwrap().pending_file.clone()?;
        let data = fs::read(path).ok()?;
        if data.is_empty() {
            return None;
        }
        Some(Unsent {
            text: String::from_utf8_lossy(&data).into_owned(),
            bytes: data.len(),
        })
    }

    pub fn mark_sent(&self, bytes: usize) {
        let path = self.state.lock().unwrap().pending_file.clone();
        let Some(path) = path else {
            return;
        };
        let Ok(data) = fs::read(&path) else {
            return;
        };
        let rest = if data.len() > bytes { &data[bytes..] } else { &[] };
        let _ = write_atomic(&path, rest);
    }

    fn line(entry: &Entry) -> String {
        format!(
            "{} [{}] {}",
            entry.date.format("%Y-%m-%dT%H:%M:%SZ"),
            entry.category,
            entry.message
        )
    }
}

fn append_line(path: &Path, line: &str) {
    let data = format!("{line}\n");
    match fs::OpenOptions::new().append(true).create(true).open(path) {
        Ok(mut file) => {
            let _ = file.write_all(data.as_bytes());
        }
        Err(_) => {
            let _ = write_atomic(path, data.as_bytes());
        }
    }
}

fn trim_if_large(path: &Path) {
    let Ok(metadata) = fs::metadata(path) else {
        return;
    };
    if metadata.len() as usize <= PENDING_LIMIT {
        return;
    }
    let Ok(data) = fs::read(path) else {
        return;
    };
    let mut start = data.len() - PENDING_LIMIT / 2;
    while start < data.len() && data[start] != b'\n' {
        start += 1;
    }
    let kept = if start < data.len() { &data[start + 1..] } else { &[] };
    let mut replacement = "… older entries dropped: the log was not sent for too long\n"
        .as_bytes()
        .to_vec();
    replacement.extend_from_slice(kept);
    let _ = write_atomic(path, &replacement);
}

pub fn scrub(text: &str) -> String {
    static API_KEY: OnceLock<Regex> = OnceLock::new();
    static TOKEN: OnceLock<Regex> = OnceLock::new();
    let api_key = API_KEY.get_or_init(|| Regex::new(r#"(?i)(api_?key=)[^&\s"]+"#).unwrap());
    let token = TOKEN.get_or_init(|| Regex::new(r#"(Token=")[^"]*"#).unwrap());
    let result = api_key.replace_all(text, "$1…");
    token.replace_all(&result, "$1…").into_owned()
}

pub trait LogDocumentSender {
    fn send_log(&self, document: &str) -> impl Future<Output = Result<(), JellyfinError>> + Send;
}

impl LogDocumentSender for JellyfinClient {
    fn send_log(&self, document: &str) -> impl Future<Output = Result<(), JellyfinError>> + Send {
        JellyfinClient::send_log(self, document)
    }
}

pub struct LogUploader {
    sending: AtomicBool,
}

impl Default for LogUploader {
    fn default() -> Self {
        Self::new()
    }
}

impl LogUploader {
    pub fn new() -> Self {
        Self {
            sending: AtomicBool::new(false),
        }
    }

    pub async fn send(
        &self,
        reason: &str,
        header: &str,
        client: &impl LogDocumentSender,
        diagnostics: &Diagnostics,
    ) -> bool {
        if self.sending.swap(true, Ordering::AcqRel) {
            return false;
        }
        let _reset = SendingReset(&self.sending);
        let Some(unsent) = diagnostics.unsent() else {
            return false;
        };
        let document = Self::document(reason, header, &unsent.text);
        match client.send_log(&document).await {
            Ok(()) => {
                diagnostics.mark_sent(unsent.bytes);
                true
            }
            Err(_) => false,
        }
    }

    pub fn document(reason: &str, header: &str, body: &str) -> String {
        let lines = body.split('\n').filter(|line| !line.is_empty()).count();
        format!(
            "Sent automatically: {reason}\n{header}\n{lines} entr{} since the last log\n\n{body}",
            if lines == 1 { "y" } else { "ies" }
        )
    }
}

struct SendingReset<'a>(&'a AtomicBool);

impl Drop for SendingReset<'_> {
    fn drop(&mut self) {
        self.0.store(false, Ordering::Release);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unsent_log_is_scrubbed_and_acknowledged_by_bytes() {
        let temp = tempfile::tempdir().unwrap();
        let log = Diagnostics::new();
        log.record("startup", "before there is anywhere to keep it");
        assert!(log.unsent().is_none());
        log.persist(temp.path()).unwrap();
        log.record("playback", "one ApiKey=secret");
        let first = log.unsent().unwrap();
        assert!(first.text.contains("[playback] one ApiKey=…"));
        assert!(!first.text.contains("secret"));
        assert!(!first.text.contains("before there is"));
        log.record("playback", "two");
        log.mark_sent(first.bytes);
        let rest = log.unsent().unwrap();
        assert!(rest.text.contains("[playback] two"));
        assert!(!rest.text.contains("one"));
        log.mark_sent(rest.bytes);
        assert!(log.unsent().is_none());
        assert!(log.text().contains("one ApiKey=…"));
    }

    #[test]
    fn document_says_reason_and_entry_count() {
        let document = LogUploader::document("a video was closed", "jellymc 0.1", "a\nb\n");
        assert!(
            document.starts_with(
                "Sent automatically: a video was closed\njellymc 0.1\n2 entries since the last log\n\na\nb"
            )
        );
    }

    #[test]
    fn scrub_removes_api_keys_and_tokens() {
        assert_eq!(scrub("Token=\"secret\" and ApiKey=other"), "Token=\"…\" and ApiKey=…");
    }

    struct Sender {
        fail: bool,
    }

    impl LogDocumentSender for Sender {
        fn send_log(&self, _document: &str) -> impl Future<Output = Result<(), JellyfinError>> + Send {
            let fail = self.fail;
            async move {
                if fail {
                    Err(JellyfinError::new(crate::client::ErrorKind::Transport, "offline"))
                } else {
                    Ok(())
                }
            }
        }
    }

    #[tokio::test]
    async fn failed_upload_keeps_the_log() {
        let temp = tempfile::tempdir().unwrap();
        let log = Diagnostics::new();
        log.persist(temp.path()).unwrap();
        log.record("playback", "one");
        let uploader = LogUploader::new();
        assert!(!uploader.send("test", "header", &Sender { fail: true }, &log).await);
        assert!(log.unsent().is_some());
        assert!(uploader.send("test", "header", &Sender { fail: false }, &log).await);
        assert!(log.unsent().is_none());
    }
}
