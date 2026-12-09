use std::error::Error;
use std::fs;

use hypha_domain::answers::{Code, Failure};
use hypha_store::{FILE, FOLDER, busy, create, find, read, write};
use hypha_testkit::fresh;
use rusqlite::Connection;
use rusqlite::config::DbConfig;

#[test]
fn a_store_busy_past_the_timeout_says_to_try_again() -> Result<(), Box<dyn Error>> {
    let site = create(&fresh!("busy")?)?;
    let holder = Connection::open(&site.store)?;
    holder.execute_batch("BEGIN IMMEDIATE")?;
    assert_eq!(find(&site.project)?, site);
    assert_eq!(read(&site, |ledger| ledger.newest())?, 0);
    let failure = write(&site, |ledger| ledger.newest())
        .err()
        .ok_or("a write passed a held lock")?;
    holder.execute_batch("COMMIT")?;
    assert_eq!(failure.code, Code::Storage);
    assert_eq!(
        failure.message,
        format!(
            "{} stayed busy with other calls for 5 s, so this call wrote nothing: try again",
            site.store.display()
        )
    );
    assert!(busy(&site, &failure));
    let other = Failure::new(Code::Storage, format!("{}: disk I/O error", site.store.display()));
    assert!(!busy(&site, &other));
    assert_eq!(write(&site, |ledger| ledger.newest())?, 0);
    Ok(())
}

#[test]
fn opening_or_reading_closes_without_folding_the_log_and_a_write_closing_last_folds_it_in() -> Result<(), Box<dyn Error>>
{
    let site = create(&fresh!("log")?)?;
    let log = site.store.with_extension("db-wal");
    let holder = Connection::open(&site.store)?;
    holder.set_db_config(DbConfig::SQLITE_DBCONFIG_NO_CKPT_ON_CLOSE, true)?;
    let tables: i64 = holder.query_row("SELECT count(*) FROM sqlite_master", [], |row| row.get(0))?;
    assert!(tables > 0);
    write(&site, |ledger| ledger.set("first", "kept"))?;
    drop(holder);
    let held = fs::metadata(&log)?.len();
    assert!(held > 0);
    let first = vec![("first".to_owned(), "kept".to_owned())];
    assert_eq!(read(&site, |ledger| ledger.settings())?, first);
    assert_eq!(fs::metadata(&log).map(|meta| meta.len()).ok(), Some(held));
    assert_eq!(find(&site.project)?, site);
    assert_eq!(fs::metadata(&log).map(|meta| meta.len()).ok(), Some(held));
    write(&site, |ledger| ledger.set("second", "kept"))?;
    assert!(!log.exists(), "{} stayed after the last write closed", log.display());
    let copy = fresh!("log-copy")?;
    fs::create_dir(copy.join(FOLDER))?;
    fs::copy(&site.store, copy.join(FOLDER).join(FILE))?;
    assert_eq!(read(&find(&copy)?, |ledger| ledger.settings())?.len(), 2);
    Ok(())
}

#[test]
fn a_call_waiting_for_the_store_queues_on_a_blocking_lock() -> Result<(), Box<dyn Error>> {
    let site = create(&fresh!("queue")?)?;
    let connection = Connection::open(&site.store)?;
    let blocking: bool =
        connection.query_row("SELECT sqlite_compileoption_used('ENABLE_SETLK_TIMEOUT')", [], |row| {
            row.get(0)
        })?;
    assert!(blocking);
    Ok(())
}
