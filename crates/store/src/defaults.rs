use std::fs;
use std::path::{Path, PathBuf};

use hypha_domain::answers::{Code, Failure};
use hypha_domain::defaults::FILE;

use crate::files::put;
use crate::ledger::storage;

pub fn default_drive(home: &Path) -> Result<Option<String>, Failure> {
    if home.as_os_str().is_empty() {
        return Ok(None);
    }
    let path = home.join(FILE);
    if !path.try_exists().map_err(storage(&path))? {
        return Ok(None);
    }
    fs::read_to_string(&path).map(Some).map_err(storage(&path))
}

pub fn keep_default_drive(home: &Path, text: &str) -> Result<PathBuf, Failure> {
    if home.as_os_str().is_empty() {
        return Err(Failure::new(
            Code::Missing,
            "no home folder keeps your default scheduler setup: set HYPHA_HOME to a folder",
        ));
    }
    fs::create_dir_all(home).map_err(storage(home))?;
    let path = home.join(FILE);
    put(&path, text)?;
    Ok(path)
}
