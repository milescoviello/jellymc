use std::fs;
use std::io::{self, Write};
use std::path::PathBuf;

use serde::{Deserialize, Serialize};
use uuid::Uuid;

pub const SESSION_ACCOUNT: &str = "session";
pub const PIN_ACCOUNT: &str = "app-pin";

pub trait SecretStore: Send + Sync {
    fn read(&self, account: &str) -> Option<Vec<u8>>;
    fn write(&self, account: &str, data: &[u8]) -> io::Result<()>;
    fn delete(&self, account: &str) -> io::Result<()>;
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StoredSession {
    pub addresses: Vec<String>,
    pub server_id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub server_name: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub server_version: Option<String>,
    pub user_id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub user_name: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub user_image_tag: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub is_administrator: Option<bool>,
    pub token: String,
}

pub fn load_session(store: &dyn SecretStore) -> Option<StoredSession> {
    serde_json::from_slice(&store.read(SESSION_ACCOUNT)?).ok()
}

pub fn save_session(store: &dyn SecretStore, session: &StoredSession) -> io::Result<()> {
    let data = serde_json::to_vec(session).map_err(io::Error::other)?;
    store.write(SESSION_ACCOUNT, &data)
}

pub fn clear_session(store: &dyn SecretStore) -> io::Result<()> {
    store.delete(SESSION_ACCOUNT)
}

pub fn load_pin(store: &dyn SecretStore) -> Option<String> {
    store
        .read(PIN_ACCOUNT)
        .map(|data| String::from_utf8_lossy(&data).into_owned())
}

pub fn save_pin(store: &dyn SecretStore, pin: Option<&str>) -> io::Result<()> {
    match pin {
        Some(pin) => store.write(PIN_ACCOUNT, pin.as_bytes()),
        None => store.delete(PIN_ACCOUNT),
    }
}

pub struct FileSecrets {
    pub root: PathBuf,
}

impl FileSecrets {
    pub fn new(root: PathBuf) -> Self {
        Self { root }
    }

    fn file(&self, account: &str) -> PathBuf {
        self.root.join(format!(".{account}.json"))
    }
}

impl SecretStore for FileSecrets {
    fn read(&self, account: &str) -> Option<Vec<u8>> {
        fs::read(self.file(account)).ok()
    }

    fn write(&self, account: &str, data: &[u8]) -> io::Result<()> {
        fs::create_dir_all(&self.root)?;
        restrict_directory(&self.root)?;
        let temporary = self
            .root
            .join(format!(".{}.tmp", Uuid::new_v4().to_string().to_uppercase()));
        let written = create_private(&temporary).and_then(|mut file| file.write_all(data));
        let moved = written.and_then(|()| fs::rename(&temporary, self.file(account)));
        if moved.is_err() {
            let _ = fs::remove_file(&temporary);
        }
        moved
    }

    fn delete(&self, account: &str) -> io::Result<()> {
        match fs::remove_file(self.file(account)) {
            Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(()),
            result => result,
        }
    }
}

#[cfg(unix)]
fn create_private(path: &std::path::Path) -> io::Result<fs::File> {
    use std::os::unix::fs::OpenOptionsExt;
    fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o600)
        .open(path)
}

#[cfg(not(unix))]
fn create_private(path: &std::path::Path) -> io::Result<fs::File> {
    fs::File::create_new(path)
}

#[cfg(unix)]
fn restrict_directory(path: &std::path::Path) -> io::Result<()> {
    use std::os::unix::fs::PermissionsExt;
    fs::set_permissions(path, fs::Permissions::from_mode(0o700))
}

#[cfg(not(unix))]
fn restrict_directory(_path: &std::path::Path) -> io::Result<()> {
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn session() -> StoredSession {
        StoredSession {
            addresses: vec!["http://172.16.0.20:8096".into()],
            server_id: "server-1".into(),
            server_name: Some("Test Server".into()),
            server_version: None,
            user_id: "user-1".into(),
            user_name: Some("viewer".into()),
            user_image_tag: None,
            is_administrator: Some(false),
            token: "secret-token".into(),
        }
    }

    #[test]
    fn reads_the_session_swift_wrote() {
        let temp = tempfile::tempdir().unwrap();
        let swift = r#"{"addresses":["http:\/\/172.16.0.20:8096","https:\/\/jelly.example.com"],"serverId":"server-1","serverName":"Test Server","userId":"user-1","userName":"viewer","isAdministrator":true,"token":"secret-token"}"#;
        fs::write(temp.path().join(".session.json"), swift).unwrap();
        let store = FileSecrets::new(temp.path().to_path_buf());
        let loaded = load_session(&store).unwrap();
        assert_eq!(loaded.addresses[1], "https://jelly.example.com");
        assert_eq!(loaded.is_administrator, Some(true));
        assert_eq!(loaded.server_version, None);
    }

    #[test]
    fn writes_private_files_swift_can_read() {
        let temp = tempfile::tempdir().unwrap();
        let store = FileSecrets::new(temp.path().join("jellymc"));
        save_session(&store, &session()).unwrap();
        let path = temp.path().join("jellymc/.session.json");
        let written: serde_json::Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
        assert_eq!(written["serverId"], "server-1");
        assert!(written.get("serverVersion").is_none());
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            assert_eq!(fs::metadata(&path).unwrap().permissions().mode() & 0o777, 0o600);
            let directory = fs::metadata(temp.path().join("jellymc")).unwrap();
            assert_eq!(directory.permissions().mode() & 0o777, 0o700);
        }
        assert_eq!(load_session(&store), Some(session()));
        let leftovers = fs::read_dir(temp.path().join("jellymc")).unwrap().count();
        assert_eq!(leftovers, 1);
        clear_session(&store).unwrap();
        assert!(load_session(&store).is_none());
        clear_session(&store).unwrap();
    }

    #[test]
    fn the_pin_is_kept_as_plain_text_beside_the_session() {
        let temp = tempfile::tempdir().unwrap();
        let store = FileSecrets::new(temp.path().to_path_buf());
        save_pin(&store, Some("1234")).unwrap();
        assert_eq!(fs::read_to_string(temp.path().join(".app-pin.json")).unwrap(), "1234");
        assert_eq!(load_pin(&store).as_deref(), Some("1234"));
        save_pin(&store, None).unwrap();
        assert!(load_pin(&store).is_none());
    }
}
