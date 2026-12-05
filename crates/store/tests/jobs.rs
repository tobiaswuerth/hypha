use std::error::Error;

use hypha_domain::values::Job;
use hypha_store::{Site, create, read, write};
use hypha_testkit::fresh;

fn job(name: &str, node: &str, started_at: i64) -> Job {
    Job {
        n: 0,
        name: name.to_owned(),
        profile: "work".to_owned(),
        node: node.to_owned(),
        started_at,
        ended_at: 0,
        ending: String::new(),
        result: String::new(),
    }
}

fn site(name: &str) -> Result<Site, Box<dyn Error>> {
    Ok(create(&fresh!(name)?)?)
}

#[test]
fn a_job_is_kept_from_its_start_and_gains_how_it_ended_once() -> Result<(), Box<dyn Error>> {
    let site = site("jobs")?;
    let numbers = write(&site, |ledger| {
        Ok([
            ledger.start_job(&job("a", "t-0001", 100))?,
            ledger.start_job(&job("b", "t-0002", 110))?,
            ledger.start_job(&job("a", "t-0001", 200))?,
        ])
    })?;
    assert_eq!(numbers, [1, 2, 3]);
    let ended = Job {
        n: 1,
        ended_at: 160,
        ending: "a ended with exit code 1".to_owned(),
        result: "nothing".to_owned(),
        ..job("a", "t-0001", 100)
    };
    let again = Job {
        result: "concluded".to_owned(),
        ..ended.clone()
    };
    let closed = write(&site, |ledger| Ok([ledger.end_job(&ended)?, ledger.end_job(&again)?]))?;
    assert_eq!(closed, [true, false]);
    let open = Job {
        n: 3,
        ..job("a", "t-0001", 200)
    };
    assert_eq!(read(&site, |ledger| ledger.jobs_of("t-0001"))?, [ended, open]);
    assert_eq!(read(&site, |ledger| ledger.jobs_of("t-0009"))?, []);
    let counted = read(&site, |ledger| {
        Ok([ledger.jobs_since(0)?, ledger.jobs_since(110)?, ledger.jobs_since(201)?])
    })?;
    assert_eq!(counted, [3, 2, 0]);
    let live = read(&site, |ledger| {
        Ok([ledger.live_job("a")?, ledger.live_job("b")?, ledger.live_job("c")?])
    })?;
    assert_eq!(
        live,
        [
            Some(Job {
                n: 3,
                ..job("a", "t-0001", 200)
            }),
            Some(Job {
                n: 2,
                ..job("b", "t-0002", 110)
            }),
            None
        ]
    );
    Ok(())
}

#[test]
fn a_job_is_found_by_its_number() -> Result<(), Box<dyn Error>> {
    let site = site("jobs-numbered")?;
    let n = write(&site, |ledger| ledger.start_job(&job("a", "t-0001", 100)))?;
    let found = read(&site, |ledger| {
        Ok([ledger.numbered_job(n)?, ledger.numbered_job(n + 1)?])
    })?;
    assert_eq!(
        found,
        [
            Some(Job {
                n,
                ..job("a", "t-0001", 100)
            }),
            None
        ]
    );
    Ok(())
}

#[test]
fn the_newest_jobs_come_first_and_the_newest_number_is_zero_before_any() -> Result<(), Box<dyn Error>> {
    let site = site("jobs-recent")?;
    assert_eq!(read(&site, |ledger| ledger.newest_job())?, 0);
    assert_eq!(read(&site, |ledger| ledger.jobs_recent(5))?, []);
    write(&site, |ledger| {
        ledger.start_job(&job("a", "t-0001", 100))?;
        ledger.start_job(&job("b", "t-0002", 110))?;
        ledger.start_job(&job("a", "t-0003", 120))
    })?;
    assert_eq!(read(&site, |ledger| ledger.newest_job())?, 3);
    let recent = read(&site, |ledger| ledger.jobs_recent(2))?;
    let numbers: Vec<i64> = recent.iter().map(|job| job.n).collect();
    assert_eq!(numbers, [3, 2]);
    assert_eq!(read(&site, |ledger| ledger.jobs_recent(10))?.len(), 3);
    Ok(())
}
