use std::fs;
use std::path::{Path, PathBuf};

use hypha_domain::answers::Failure;

use crate::Site;
use crate::ledger::storage;

pub const BRIEFS: &str = "briefs";
const NEW: &str = "hypha-new";

pub fn keep_brief(site: &Site, name: &str, content: &str) -> Result<PathBuf, Failure> {
    let path = brief(site, name);
    let folder = site.store.with_file_name(BRIEFS);
    fs::create_dir_all(&folder).map_err(storage(&folder))?;
    put(&path, content)?;
    Ok(path)
}

pub fn drop_brief(site: &Site, name: &str) -> Result<(), Failure> {
    let path = brief(site, name);
    if path.try_exists().map_err(storage(&path))? {
        fs::remove_file(&path).map_err(storage(&path))?;
    }
    Ok(())
}

fn brief(site: &Site, name: &str) -> PathBuf {
    site.store.with_file_name(BRIEFS).join(format!("{name}.md"))
}

pub fn text(path: &Path) -> Result<Option<String>, Failure> {
    if !path.try_exists().map_err(storage(path))? {
        return Ok(None);
    }
    fs::read_to_string(path).map(Some).map_err(storage(path))
}

pub fn put(path: &Path, content: &str) -> Result<(), Failure> {
    let staged = path.with_extension(NEW);
    fs::write(&staged, content).map_err(storage(path))?;
    fs::rename(&staged, path).map_err(storage(path))
}
