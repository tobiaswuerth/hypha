mod arrangements;
mod changes;
mod claims;
mod defaults;
mod files;
mod jobs;
mod layout;
mod ledger;
mod links;
mod nodes;
mod playbooks;
mod proofs;
mod registry;
mod runs;
mod search;
mod settings;
mod site;
mod templates;

use std::path::{Path, PathBuf};

use hypha_domain::answers::{Code, Failure};
use rusqlite::config::DbConfig;
use rusqlite::{Connection, TransactionBehavior};

pub use arrangements::{
    ARRANGEMENT, default_arrangement, drop_project_arrangement, keep_default_arrangement, keep_project_arrangement,
    project_arrangement,
};
pub use claims::Grab;
pub use defaults::{default_drive, keep_default_drive};
pub use files::{
    BRIEFS, CHECKS, MOST_PROOF_BYTES, MOST_STAGED, MOST_TRACE_BYTES, MOST_TRACES, ROLES, TRACES, Trace, Traced,
    drop_brief, drop_role, keep_brief, keep_role, keep_tools, open_proof_log, open_trace, read_proof_log, read_trace,
    role_file,
};
pub use layout::LAYOUT;
pub use ledger::Ledger;
pub use nodes::Filter;
pub use playbooks::{
    DEFAULT, PLAYBOOKS, default_playbook, keep_playbook, playbook_exists, playbook_file, playbook_names, set_default,
};
pub use registry::{delist, enlist, known};
pub use search::{Found, STOP_WORDS, Similar, words};
pub use site::{IGNORE, IGNORED};
pub use templates::{DEFAULT_TEMPLATES, templates_file};

use layout::migrate;
use ledger::{begin, connect, failed, stalled};
use site::{held, lookup, prepare, worktree};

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
    if !project.is_dir() {
        let message = format!("no folder {}: create it, or check the path", project.display());
        return Err(Failure::new(Code::Missing, message));
    }
    let inside = project
        .ancestors()
        .find_map(|folder| worktree(folder).map(|main| (folder, main)));
    if let Some((folder, main)) = inside {
        let message = format!(
            "{} is a git worktree, whose agents share the store of the main checkout: run hypha init in {}",
            folder.display(),
            main.display()
        );
        return Err(Failure::new(Code::Refused, message));
    }
    if let Some(existing) = project.parent().and_then(lookup) {
        return Err(held(&existing));
    }
    prepare(project)?;
    open(project)
}

pub fn find(start: &Path) -> Result<Site, Failure> {
    let project = lookup(start).ok_or_else(|| {
        let message = format!(
            "no project in {} or above it: run hypha init in the project's folder",
            start.display()
        );
        Failure::new(Code::Missing, message)
    })?;
    open(&project)
}

pub fn write<T>(site: &Site, work: impl FnOnce(&mut Ledger<'_>) -> Result<T, Failure>) -> Result<T, Failure> {
    let mut connection = connect(&site.store)?;
    let mut ledger = begin(&mut connection, &site.store, TransactionBehavior::Immediate)?;
    let answer = work(&mut ledger)?;
    ledger.commit()?;
    Ok(answer)
}

pub fn read<T>(site: &Site, work: impl FnOnce(&mut Ledger<'_>) -> Result<T, Failure>) -> Result<T, Failure> {
    let mut connection = connect(&site.store)?;
    connection
        .pragma_update(None, "query_only", true)
        .map_err(failed(&site.store))?;
    left_unfolded(&connection, &site.store)?;
    let mut ledger = begin(&mut connection, &site.store, TransactionBehavior::Deferred)?;
    work(&mut ledger)
}

#[must_use]
pub fn busy(site: &Site, failure: &Failure) -> bool {
    *failure == stalled(&site.store)
}

fn left_unfolded(connection: &Connection, store: &Path) -> Result<(), Failure> {
    connection
        .set_db_config(DbConfig::SQLITE_DBCONFIG_NO_CKPT_ON_CLOSE, true)
        .map(drop)
        .map_err(failed(store))
}

fn open(project: &Path) -> Result<Site, Failure> {
    let store = project.join(FOLDER).join(FILE);
    let mut connection = connect(&store)?;
    left_unfolded(&connection, &store)?;
    let journal = connection
        .pragma_query_value(None, "journal_mode", |row| row.get(0))
        .map_err(failed(&store))?;
    migrate(&mut connection, &store)?;
    Ok(Site {
        project: project.to_path_buf(),
        store,
        journal,
    })
}
