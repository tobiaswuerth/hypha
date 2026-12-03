use std::fs;
use std::path::{Path, PathBuf};

use hypha_domain::answers::{Code, Failure};
use hypha_domain::health::JOURNAL;
use hypha_domain::worktrees::{GIT, main_checkout};

use crate::ledger::{connect, failed, storage};
use crate::{FILE, FOLDER};

pub const IGNORE: &str = ".gitignore";
pub const IGNORED: &str = "*\n";

pub fn lookup(start: &Path) -> Option<PathBuf> {
    start.ancestors().find_map(|folder| {
        let main = worktree(folder).filter(|main| stored(main));
        main.or_else(|| stored(folder).then(|| folder.to_path_buf()))
    })
}

pub fn worktree(folder: &Path) -> Option<PathBuf> {
    let pointer = fs::read_to_string(folder.join(GIT)).ok()?;
    main_checkout(&pointer, &folder.to_string_lossy()).map(PathBuf::from)
}

pub fn prepare(project: &Path) -> Result<(), Failure> {
    let folder = project.join(FOLDER);
    let store = folder.join(FILE);
    fs::create_dir(&folder).or_else(|error| {
        if folder.is_dir() {
            Ok(())
        } else {
            Err(storage(&folder)(error))
        }
    })?;
    fs::File::create_new(&store).map_err(|error| {
        if store.is_file() {
            held(project)
        } else {
            storage(&store)(error)
        }
    })?;
    let settled = settle(&folder, &store);
    if settled.is_err() {
        fs::remove_file(&store).ok();
    }
    settled
}

pub fn held(project: &Path) -> Failure {
    let message = format!(
        "{} already holds a project: open it in the view, or run hypha status there",
        project.display()
    );
    Failure::new(Code::Exists, message)
}

fn settle(folder: &Path, store: &Path) -> Result<(), Failure> {
    fs::write(folder.join(IGNORE), IGNORED).map_err(storage(folder))?;
    connect(store)?
        .pragma_update(None, "journal_mode", JOURNAL)
        .map_err(failed(store))
}

fn stored(folder: &Path) -> bool {
    folder.join(FOLDER).join(FILE).is_file()
}
