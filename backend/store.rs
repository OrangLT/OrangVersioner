use std::fs;
use std::io::ErrorKind;
use std::path::Path;
use anyhow::{Context, Result};
use serde::Serialize;
use serde::de::DeserializeOwned;

pub const CATALOG: &str = "data/catalog.json";
pub const STATE: &str = "data/state.json";
pub const CHECK: &str = "data/check.json";
pub const SITE: &str = "data/site.json";
pub const PUBLIC: &str = "frontend/public";

pub fn read<T: DeserializeOwned>(path: &str) -> Result<T> {
    let text = fs::read_to_string(path).with_context(|| format!("cannot read {path}"))?;
    serde_json::from_str(&text).with_context(|| format!("{path} is not valid"))
}

// missing file is fine
pub fn read_optional<T: DeserializeOwned>(path: &str) -> Result<Option<T>> {
    match fs::metadata(path) {
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(None),
        _ => read(path).map(Some),
    }
}

pub fn write(path: impl AsRef<Path>, content: &str) -> Result<()> {
    let path = path.as_ref();
    if let Some(folder) = path.parent() {
        fs::create_dir_all(folder)
            .with_context(|| format!("cannot create {}", folder.display()))?;
    }
    // no half written files
    let partial = path.with_added_extension("tmp");
    fs::write(&partial, content)
        .and_then(|()| fs::rename(&partial, path))
        .with_context(|| format!("cannot write {}", path.display()))
}
pub fn write_json(path: impl AsRef<Path>, value: &impl Serialize) -> Result<()> {write(path, &serde_json::to_string_pretty(value)?)}

// missing folder is fine
pub fn clear(folder: &Path) -> Result<()> {
    match fs::remove_dir_all(folder) {
        Err(error) if error.kind() != ErrorKind::NotFound => {
            Err(error).with_context(|| format!("cannot clear {}", folder.display()))
        }
        _ => Ok(()),
}   }