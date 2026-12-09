use std::error::Error;
use std::fs;
use std::path::{Path, PathBuf};
use std::thread;

use hypha_domain::answers::{Code, Failure};
use hypha_store::{FILE, FOLDER, LAYOUT, Site, busy, create, find, read};
use hypha_testkit::fresh;
use rusqlite::Connection;

const FROZEN: &str = "tests/layouts";
const TABLES: [&str; 8] = [
    "agent",
    "change",
    "checkpoint",
    "lease",
    "link",
    "node",
    "node_text",
    "setting",
];

fn scaffold(name: &str) -> Result<PathBuf, Box<dyn Error>> {
    let project = fresh!(name)?;
    fs::create_dir(project.join(FOLDER))?;
    let connection = Connection::open(project.join(FOLDER).join(FILE))?;
    connection.pragma_update(None, "journal_mode", "wal")?;
    Ok(project)
}

fn version(store: &Path) -> Result<i64, Box<dyn Error>> {
    Ok(Connection::open(store)?.pragma_query_value(None, "user_version", |row| row.get(0))?)
}

fn tables(site: &Site) -> Result<Vec<String>, Box<dyn Error>> {
    let connection = Connection::open(&site.store)?;
    let mut statement = connection.prepare(
        "SELECT name FROM sqlite_master WHERE type = 'table' AND name IN (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8) ORDER BY name",
    )?;
    let names = statement.query_map(TABLES, |row| row.get(0))?;
    Ok(names.collect::<Result<Vec<String>, _>>()?)
}

#[test]
fn a_created_store_has_every_step_of_the_layout() -> Result<(), Box<dyn Error>> {
    let site = create(&fresh!("layout")?)?;
    assert_eq!(version(&site.store)?, i64::try_from(LAYOUT.len())?);
    assert_eq!(tables(&site)?, TABLES);
    assert_eq!(read(&site, |ledger| ledger.integrity())?, ["ok"]);
    Ok(())
}

#[test]
fn a_scaffold_store_without_tables_is_migrated_when_found() -> Result<(), Box<dyn Error>> {
    let project = scaffold("scaffold")?;
    assert_eq!(version(&project.join(FOLDER).join(FILE))?, 0);
    let site = find(&project)?;
    assert_eq!(site.journal, "wal");
    assert_eq!(version(&site.store)?, i64::try_from(LAYOUT.len())?);
    assert_eq!(tables(&site)?, TABLES);
    assert_eq!(find(&project)?, site);
    Ok(())
}

#[test]
fn a_store_of_layout_four_gains_the_pid_of_its_runs_and_keeps_them() -> Result<(), Box<dyn Error>> {
    let project = scaffold("pid-upgrade")?;
    let store = project.join(FOLDER).join(FILE);
    let connection = Connection::open(&store)?;
    for step in LAYOUT.iter().take(4) {
        connection.execute_batch(step)?;
    }
    connection.execute(
        "INSERT INTO run (name, command, started_at, until) VALUES ('a', 'agent', 100, 900)",
        [],
    )?;
    connection.pragma_update(None, "user_version", 4)?;
    drop(connection);
    let site = find(&project)?;
    assert_eq!(version(&site.store)?, i64::try_from(LAYOUT.len())?);
    let kept = read(&site, |ledger| Ok((ledger.runs(200)?.len(), ledger.run_pid("a", 200)?)))?;
    assert_eq!(kept, (1, 0));
    Ok(())
}

#[test]
fn a_store_of_layout_six_orders_its_ended_jobs_by_the_clock_and_counts_a_tie_as_before() -> Result<(), Box<dyn Error>> {
    let project = scaffold("order-upgrade")?;
    let store = project.join(FOLDER).join(FILE);
    let connection = Connection::open(&store)?;
    for step in LAYOUT.iter().take(6) {
        connection.execute_batch(step)?;
    }
    connection.execute_batch(
        "INSERT INTO change (at, actor, entity, op) VALUES (150, 'a', 't-0001', 'add'), (160, 'a', 't-0002', 'add'),
           (161, 'a', 't-0003', 'add');
         INSERT INTO job (name, profile, node, started_at, ended_at, result) VALUES
           ('a', 'work', 't-0001', 100, 160, 'nothing'), ('p', 'plan', '', 160, 170, 'planned'),
           ('b', 'work', 't-0002', 161, 0, '');",
    )?;
    connection.pragma_update(None, "user_version", 6)?;
    drop(connection);
    let site = find(&project)?;
    let jobs = read(&site, |ledger| ledger.jobs_recent(5))?;
    let order: Vec<(i64, i64, i64)> = jobs.iter().map(|job| (job.n, job.ended_seq, job.ended_n)).collect();
    assert_eq!(order, [(3, 0, 0), (2, 3, 3), (1, 2, 2)]);
    Ok(())
}

#[test]
fn a_store_of_layout_seven_orders_its_job_starts_by_the_clock_and_counts_a_tie_as_after() -> Result<(), Box<dyn Error>>
{
    let project = scaffold("start-upgrade")?;
    let store = project.join(FOLDER).join(FILE);
    let connection = Connection::open(&store)?;
    for step in LAYOUT.iter().take(7) {
        connection.execute_batch(step)?;
    }
    connection.execute_batch(
        "INSERT INTO change (at, actor, entity, op) VALUES (150, 'a', 't-0001', 'add'), (160, 'a', 't-0002', 'add'),
           (161, 'a', 't-0003', 'add');
         INSERT INTO job (name, profile, node, started_at) VALUES ('a', 'work', 't-0001', 100),
           ('r', 'review', 't-0001', 160), ('b', 'work', 't-0002', 162);",
    )?;
    connection.pragma_update(None, "user_version", 7)?;
    drop(connection);
    let site = find(&project)?;
    let jobs = read(&site, |ledger| ledger.jobs_recent(5))?;
    let order: Vec<(i64, i64)> = jobs.iter().map(|job| (job.n, job.started_seq)).collect();
    assert_eq!(order, [(3, 3), (2, 1), (1, 0)]);
    Ok(())
}

#[test]
fn a_store_of_layout_eight_keeps_its_runs_and_none_of_them_wrote_the_summary_of_the_project()
-> Result<(), Box<dyn Error>> {
    let project = scaffold("overview-upgrade")?;
    let store = project.join(FOLDER).join(FILE);
    let connection = Connection::open(&store)?;
    for step in LAYOUT.iter().take(8) {
        connection.execute_batch(step)?;
    }
    connection.execute_batch(
        "INSERT INTO job (name, profile, node, started_at) VALUES ('a', 'tidy', '', 100), ('b', 'work', 't-0001', 160);",
    )?;
    connection.pragma_update(None, "user_version", 8)?;
    drop(connection);
    let site = find(&project)?;
    assert_eq!(read(&site, |ledger| ledger.jobs_from(0, 0))?, 2);
    assert_eq!(read(&site, |ledger| ledger.overview_job())?, 0);
    Ok(())
}

#[test]
fn opening_a_store_of_this_layout_writes_nothing() -> Result<(), Box<dyn Error>> {
    let site = create(&fresh!("current")?)?;
    let watcher = Connection::open(&site.store)?;
    let before: i64 = watcher.pragma_query_value(None, "data_version", |row| row.get(0))?;
    assert_eq!(find(&site.project)?, site);
    let after: i64 = watcher.pragma_query_value(None, "data_version", |row| row.get(0))?;
    assert_eq!(after, before);
    Ok(())
}

#[test]
fn a_store_written_by_a_newer_hypha_is_refused() -> Result<(), Box<dyn Error>> {
    let project = scaffold("newer")?;
    let store = project.join(FOLDER).join(FILE);
    Connection::open(&store)?.pragma_update(None, "user_version", 99)?;
    let failure = find(&project).err().ok_or("a newer store was opened")?;
    assert_eq!(failure.code, Code::Storage);
    assert!(failure.message.starts_with(&store.display().to_string()));
    let told = format!(
        "the store was written by a newer hypha (layout 99, this one knows {}): upgrade hypha",
        LAYOUT.len()
    );
    assert!(failure.message.ends_with(&told));
    assert_eq!(version(&store)?, 99);
    Ok(())
}

#[test]
fn two_threads_opening_one_scaffold_store_migrate_it_once_and_fail_only_on_a_busy_store() -> Result<(), Box<dyn Error>>
{
    let project = scaffold("threads")?;
    let opened: Vec<Result<Site, Failure>> = thread::scope(|scope| {
        let first = scope.spawn(|| find(&project));
        let second = scope.spawn(|| find(&project));
        [first.join(), second.join()].into_iter().flatten().collect()
    });
    assert_eq!(opened.len(), 2);
    let site = find(&project)?;
    for outcome in &opened {
        match outcome {
            Ok(found) => assert_eq!(found, &site),
            Err(failure) => assert!(busy(&site, failure), "{failure:?}"),
        }
    }
    assert_eq!(version(&site.store)?, i64::try_from(LAYOUT.len())?);
    assert_eq!(tables(&site)?, TABLES);
    Ok(())
}

#[test]
fn of_two_concurrent_creations_one_creates_and_the_other_is_told_it_exists() -> Result<(), Box<dyn Error>> {
    let project = fresh!("race")?;
    let created: Vec<Result<Site, Failure>> = thread::scope(|scope| {
        let first = scope.spawn(|| create(&project));
        let second = scope.spawn(|| create(&project));
        [first.join(), second.join()].into_iter().flatten().collect()
    });
    assert_eq!(created.len(), 2);
    let codes: Vec<Option<Code>> = created
        .iter()
        .map(|outcome| outcome.as_ref().err().map(|failure| failure.code))
        .collect();
    assert!(codes.contains(&None));
    assert!(codes.contains(&Some(Code::Exists)));
    let site = find(&project)?;
    assert_eq!(version(&site.store)?, i64::try_from(LAYOUT.len())?);
    Ok(())
}

#[test]
fn every_layout_step_is_its_frozen_copy_byte_for_byte() -> Result<(), Box<dyn Error>> {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join(FROZEN);
    let copies: Vec<String> = (1..=LAYOUT.len())
        .map(|step| fs::read_to_string(folder.join(format!("{step:04}.sql"))).unwrap_or_default())
        .collect();
    assert_eq!(
        copies, LAYOUT,
        "a step of LAYOUT differs from its copy in {FROZEN}: a released step is never edited, so undo the change and \
         add what the store needs as a new step, with its copy as the next file there"
    );
    assert_eq!(
        fs::read_dir(&folder)?.count(),
        LAYOUT.len(),
        "{FROZEN} holds a file that is no step of LAYOUT: remove it, or add its step"
    );
    Ok(())
}
