use std::error::Error;

use hypha_domain::values::{Change, Job, Operation};
use hypha_store::{Site, create, read, write};
use hypha_testkit::fresh;

fn job(name: &str, node: &str, started_at: i64) -> Job {
    Job::new(name, "work", node, started_at)
}

fn change(entity: &str) -> Change {
    Change {
        seq: 0,
        at: 100,
        actor: "a".to_owned(),
        entity: entity.to_owned(),
        operation: Operation::Add,
        detail: String::new(),
    }
}

#[test]
fn a_job_that_ends_records_the_newest_change_and_the_newest_job_whatever_it_is_given() -> Result<(), Box<dyn Error>> {
    let site = site("jobs-order")?;
    let ended = write(&site, |ledger| {
        let n = ledger.start_job(&job("a", "t-0001", 100))?;
        ledger.append(&change("t-0002"))?;
        ledger.append(&change("t-0003"))?;
        ledger.start_job(&job("b", "t-0002", 100))?;
        let told = Job {
            n,
            ended_at: 100,
            result: "nothing".to_owned(),
            ended_seq: 99,
            ended_n: 99,
            ..job("a", "t-0001", 100)
        };
        ledger.end_job(&told)?;
        ledger.append(&change("t-0004"))?;
        ledger.start_job(&job("c", "t-0003", 100))?;
        ledger.numbered_job(n)
    })?;
    let order = ended.map(|job| (job.ended_seq, job.ended_n));
    assert_eq!(order, Some((2, 2)));
    Ok(())
}

#[test]
fn a_job_that_starts_records_the_newest_change_whatever_it_is_given() -> Result<(), Box<dyn Error>> {
    let site = site("jobs-start-order")?;
    let told = Job {
        started_seq: 99,
        ..job("a", "t-0001", 100)
    };
    let started = write(&site, |ledger| {
        let first = ledger.start_job(&told)?;
        ledger.append(&change("t-0002"))?;
        ledger.append(&change("t-0003"))?;
        let second = ledger.start_job(&told)?;
        Ok([ledger.numbered_job(first)?, ledger.numbered_job(second)?])
    })?;
    let seqs: Vec<Option<i64>> = started
        .iter()
        .map(|job| job.as_ref().map(|job| job.started_seq))
        .collect();
    assert_eq!(seqs, [Some(0), Some(2)]);
    Ok(())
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
    let recorded = Job { ended_n: 3, ..ended };
    assert_eq!(read(&site, |ledger| ledger.jobs_of("t-0001"))?, [recorded, open]);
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

#[test]
fn jobs_that_were_lost_are_not_counted_as_runs_spent() -> Result<(), Box<dyn Error>> {
    let site = site("jobs-lost")?;
    let counted = write(&site, |ledger| {
        for (name, result) in [("a", "lost"), ("b", "returned"), ("c", "")] {
            let started = job(name, "t-0001", 100);
            let ended = Job {
                n: ledger.start_job(&started)?,
                ended_at: 120,
                result: result.to_owned(),
                ..started
            };
            ledger.end_job(&ended)?;
        }
        ledger.jobs_since(0)
    })?;
    assert_eq!(counted, 2);
    Ok(())
}
