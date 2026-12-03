use std::fs;
use std::path::Path;

use hypha_domain::answers::Failure;

use crate::ledger::storage;

const NEW: &str = "hypha-new";

pub fn text(path: &Path) -> Result<Option<String>, Failure> {
    if !path.try_exists().map_err(storage(path))? {
        return Ok(None);
    }
    fs::read_to_string(path).map(Some).map_err(storage(path))
}

pub fn put(path: &Path, content: &str) -> Result<(), Failure> {
    let staged = path.with_extension(NEW);
    path.parent()
        .map(fs::create_dir_all)
        .transpose()
        .map_err(storage(path))?;
    fs::write(&staged, content).map_err(storage(path))?;
    fs::rename(&staged, path).map_err(storage(path))
}
