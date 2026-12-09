use std::fs;
use std::path::Path;

use hypha_domain::answers::{Code, Failure};

use crate::Site;
use crate::files::put;
use crate::ledger::storage;

pub const ARRANGEMENT: &str = "layout.json";

pub fn homeless(what: &str) -> Failure {
    Failure::new(
        Code::Missing,
        format!("no home folder keeps {what}: set HYPHA_HOME to a folder"),
    )
}

pub fn default_arrangement(registry: &Path) -> Result<Option<String>, Failure> {
    if registry.as_os_str().is_empty() {
        return Ok(None);
    }
    read(&registry.with_file_name(ARRANGEMENT))
}

pub fn keep_default_arrangement(registry: &Path, text: &str) -> Result<(), Failure> {
    if registry.as_os_str().is_empty() {
        return Err(homeless("your default layout"));
    }
    let path = registry.with_file_name(ARRANGEMENT);
    let folder = path.parent().unwrap_or(Path::new(""));
    fs::create_dir_all(folder).map_err(storage(folder))?;
    put(&path, text)
}

pub fn project_arrangement(site: &Site) -> Result<Option<String>, Failure> {
    read(&site.store.with_file_name(ARRANGEMENT))
}

pub fn keep_project_arrangement(site: &Site, text: &str) -> Result<(), Failure> {
    put(&site.store.with_file_name(ARRANGEMENT), text)
}

pub fn drop_project_arrangement(site: &Site) -> Result<(), Failure> {
    let path = site.store.with_file_name(ARRANGEMENT);
    if path.try_exists().map_err(storage(&path))? {
        fs::remove_file(&path).map_err(storage(&path))?;
    }
    Ok(())
}

fn read(path: &Path) -> Result<Option<String>, Failure> {
    if !path.try_exists().map_err(storage(path))? {
        return Ok(None);
    }
    fs::read_to_string(path).map(Some).map_err(storage(path))
}
