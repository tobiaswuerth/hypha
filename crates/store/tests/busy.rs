use std::error::Error;

use hypha_domain::answers::{Code, Failure};
use hypha_store::{busy, create, find, read, write};
use hypha_testkit::fresh;
use rusqlite::Connection;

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
