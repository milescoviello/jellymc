use std::fs;
use std::io;
use std::path::Path;
use std::process::Command;

use uuid::Uuid;

use crate::paths::{Paths, write_atomic};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeviceInfo {
    pub id: String,
    pub name: String,
    pub app_version: String,
    pub build: String,
}

impl DeviceInfo {
    pub fn load(paths: &Paths) -> io::Result<Self> {
        Self::load_with_metadata(
            paths,
            host_name(),
            env!("CARGO_PKG_VERSION"),
            format!("0 ({})", option_env!("GIT_COMMIT").unwrap_or("local")),
        )
    }

    pub fn load_with_metadata(
        paths: &Paths,
        name: impl Into<String>,
        app_version: impl Into<String>,
        build: impl Into<String>,
    ) -> io::Result<Self> {
        Ok(Self {
            id: device_id(&paths.root.join("device-id"))?,
            name: name.into(),
            app_version: app_version.into(),
            build: build.into(),
        })
    }
}

pub fn device_id(path: &Path) -> io::Result<String> {
    if let Ok(saved) = fs::read_to_string(path) {
        let saved = saved.trim();
        if !saved.is_empty() {
            return Ok(saved.to_string());
        }
    }
    let made = Uuid::new_v4().to_string();
    write_atomic(path, made.as_bytes())?;
    Ok(made)
}

fn host_name() -> String {
    let from_environment = std::env::var("HOSTNAME").ok();
    let from_command = Command::new("hostname")
        .output()
        .ok()
        .and_then(|output| String::from_utf8(output.stdout).ok())
        .map(|name| name.trim().to_string());
    from_environment
        .or(from_command)
        .filter(|name| !name.is_empty() && name != "localhost")
        .unwrap_or_else(|| "Linux".into())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn id_survives_reloads_and_metadata_is_explicit() {
        let temp = tempfile::tempdir().unwrap();
        let paths = Paths::new(temp.path().join("data"), temp.path().join("cache"));
        paths.bootstrap().unwrap();
        let first = DeviceInfo::load_with_metadata(&paths, "Test device", "0.1.0", "1 (test)").unwrap();
        let second = DeviceInfo::load_with_metadata(&paths, "Test device", "0.1.0", "1 (test)").unwrap();
        assert_eq!(first, second);
        assert!(!first.id.is_empty());
        assert_eq!(first.name, "Test device");
        assert_eq!(first.app_version, "0.1.0");
        assert_eq!(first.build, "1 (test)");
        assert_eq!(fs::read_to_string(paths.root.join("device-id")).unwrap(), first.id);
    }
}
