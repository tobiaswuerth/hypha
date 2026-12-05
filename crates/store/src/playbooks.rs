use std::fs;
use std::path::{Path, PathBuf};

use hypha_domain::answers::{Code, Failure};
use hypha_domain::drive::plain_name;
use hypha_domain::playbook::{EXTENSION, named};

use crate::files::put;
use crate::ledger::storage;

pub const PLAYBOOKS: &str = "playbooks";
pub const DEFAULT: &str = "default";

fn folder(home: &Path) -> Result<PathBuf, Failure> {
    if home.as_os_str().is_empty() {
        return Err(Failure::new(
            Code::Missing,
            "no home folder keeps playbooks: set HYPHA_HOME to a folder",
        ));
    }
    Ok(home.join(PLAYBOOKS))
}

fn file(home: &Path, name: &str) -> Result<PathBuf, Failure> {
    named(name)?;
    Ok(folder(home)?.join(format!("{name}.{EXTENSION}")))
}

fn present(path: &Path) -> Result<bool, Failure> {
    path.try_exists().map_err(storage(path))
}

fn read(path: &Path) -> Result<Option<String>, Failure> {
    if !present(path)? {
        return Ok(None);
    }
    fs::read_to_string(path).map(Some).map_err(storage(path))
}

pub fn playbook_names(home: &Path) -> Result<Vec<String>, Failure> {
    if home.as_os_str().is_empty() {
        return Ok(Vec::new());
    }
    let folder = folder(home)?;
    if !present(&folder)? {
        return Ok(Vec::new());
    }
    let mut names = Vec::new();
    for entry in fs::read_dir(&folder).map_err(storage(&folder))? {
        let path = entry.map_err(storage(&folder))?.path();
        let stem = path.file_stem().and_then(|stem| stem.to_str());
        let kept = path.extension().is_some_and(|extension| extension == EXTENSION) && path.is_file();
        if let Some(name) = stem.filter(|name| kept && plain_name(name)) {
            names.push(name.to_owned());
        }
    }
    names.sort();
    Ok(names)
}

pub fn playbook_file(home: &Path, name: &str) -> Result<Option<String>, Failure> {
    read(&file(home, name)?)
}

pub fn playbook_exists(home: &Path, name: &str) -> Result<bool, Failure> {
    present(&file(home, name)?)
}

pub fn keep_playbook(home: &Path, name: &str, content: &str) -> Result<PathBuf, Failure> {
    let path = file(home, name)?;
    let folder = folder(home)?;
    fs::create_dir_all(&folder).map_err(storage(&folder))?;
    put(&path, content)?;
    Ok(path)
}

pub fn default_playbook(home: &Path) -> Result<Option<String>, Failure> {
    if home.as_os_str().is_empty() {
        return Ok(None);
    }
    let kept = read(&folder(home)?.join(DEFAULT))?;
    Ok(kept.map(|name| name.trim().to_owned()).filter(|name| !name.is_empty()))
}

pub fn set_default(home: &Path, name: &str) -> Result<(), Failure> {
    named(name)?;
    let folder = folder(home)?;
    fs::create_dir_all(&folder).map_err(storage(&folder))?;
    put(&folder.join(DEFAULT), &format!("{name}\n"))
}
