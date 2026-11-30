use core::fmt::Display;
use core::time::Duration;
use std::fs;
use std::path::{Path, PathBuf};

use hypha_domain::answers::{Code, Failure};
use hypha_domain::health::JOURNAL;
use rusqlite::{Connection, OpenFlags};

pub const FOLDER: &str = ".hypha";
pub const FILE: &str = "store.db";
pub const BUSY_MILLISECONDS: u64 = 5_000;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Site {
    pub project: PathBuf,
    pub store: PathBuf,
    pub journal: String,
}

#[must_use]
pub fn sqlite() -> i32 {
    rusqlite::version_number()
}

pub fn create(project: &Path) -> Result<Site, Failure> {
    let folder = project.join(FOLDER);
    if folder.join(FILE).exists() {
        let message = format!(
            "{} already holds a project: run `hypha orient` there",
            project.display()
        );
        return Err(Failure {
            code: Code::Exists,
            message,
        });
    }
    if !folder.is_dir() {
        fs::create_dir(&folder).map_err(|error| failed(&folder, &error))?;
    }
    open(
        project,
        OpenFlags::SQLITE_OPEN_READ_WRITE | OpenFlags::SQLITE_OPEN_CREATE,
    )
}

pub fn find(start: &Path) -> Result<Site, Failure> {
    let project = start
        .ancestors()
        .find(|folder| folder.join(FOLDER).join(FILE).is_file())
        .ok_or_else(|| {
            let message = format!(
                "no project in {} or above it: run `hypha init` in the project's folder",
                start.display()
            );
            Failure {
                code: Code::Missing,
                message,
            }
        })?;
    open(project, OpenFlags::SQLITE_OPEN_READ_WRITE)
}

fn open(project: &Path, flags: OpenFlags) -> Result<Site, Failure> {
    let store = project.join(FOLDER).join(FILE);
    let journal = journal(&store, flags).map_err(|error| failed(&store, &error))?;
    Ok(Site {
        project: project.to_path_buf(),
        store,
        journal,
    })
}

fn journal(store: &Path, flags: OpenFlags) -> rusqlite::Result<String> {
    let connection = Connection::open_with_flags(store, flags)?;
    connection.busy_timeout(Duration::from_millis(BUSY_MILLISECONDS))?;
    connection.pragma_update_and_check(None, "journal_mode", JOURNAL, |row| row.get(0))
}

fn failed(path: &Path, error: &dyn Display) -> Failure {
    Failure {
        code: Code::Storage,
        message: format!("{}: {error}", path.display()),
    }
}
