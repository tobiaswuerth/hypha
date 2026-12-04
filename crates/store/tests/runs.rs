use std::error::Error;

use hypha_domain::values::Run;
use hypha_store::{Site, create, read, write};
use hypha_testkit::fresh;

fn run(name: &str, started_at: i64, until: i64) -> Run {
    Run {
        name: name.to_owned(),
        command: "agent --model small".to_owned(),
        started_at,
        until,
        stop: false,
    }
}

fn site(name: &str) -> Result<Site, Box<dyn Error>> {
    Ok(create(&fresh!(name)?)?)
}

#[test]
fn a_run_holds_its_name_while_it_beats_and_a_stale_one_gives_it_up() -> Result<(), Box<dyn Error>> {
    let site = site("runs")?;
    let started = write(&site, |ledger| {
        Ok([
            ledger.start_run(&run("a", 100, 130), 100)?,
            ledger.start_run(&run("a", 110, 140), 110)?,
            ledger.start_run(&run("b", 110, 140), 110)?,
        ])
    })?;
    assert_eq!(started, [true, false, true]);
    assert_eq!(
        read(&site, |ledger| ledger.runs(120))?,
        [run("a", 100, 130), run("b", 110, 140)]
    );
    assert_eq!(read(&site, |ledger| ledger.runs(135))?, [run("b", 110, 140)]);
    let replaced = write(&site, |ledger| ledger.start_run(&run("a", 135, 165), 135))?;
    assert!(replaced);
    assert_eq!(read(&site, |ledger| ledger.runs(150))?, [run("a", 135, 165)]);
    Ok(())
}

#[test]
fn a_beat_extends_a_run_and_says_when_it_was_asked_to_stop() -> Result<(), Box<dyn Error>> {
    let site = site("beats")?;
    let beats = write(&site, |ledger| {
        ledger.start_run(&run("a", 100, 130), 100)?;
        Ok([
            ledger.beat_run("a", 160)?,
            Some(ledger.stop_run("a", 150)?),
            ledger.beat_run("a", 170)?,
            Some(ledger.stop_run("b", 150)?),
        ])
    })?;
    assert_eq!(beats, [Some(false), Some(true), Some(true), Some(false)]);
    let stopped = Run {
        stop: true,
        ..run("a", 100, 170)
    };
    assert_eq!(read(&site, |ledger| ledger.runs(150))?, [stopped]);
    Ok(())
}

#[test]
fn a_run_keeps_the_pid_of_its_command_until_its_name_is_taken_again() -> Result<(), Box<dyn Error>> {
    let site = site("pids")?;
    let pids = write(&site, |ledger| {
        ledger.start_run(&run("a", 100, 130), 100)?;
        let fresh = ledger.run_pid("a", 110)?;
        let attached = [ledger.attach_run("a", 4242)?, ledger.attach_run("b", 7)?];
        let kept = [
            ledger.run_pid("a", 110)?,
            ledger.run_pid("a", 130)?,
            ledger.run_pid("b", 110)?,
        ];
        ledger.start_run(&run("a", 135, 165), 135)?;
        Ok((fresh, attached, kept, ledger.run_pid("a", 140)?))
    })?;
    assert_eq!(pids, (0, [true, false], [4242, 0, 0], 0));
    Ok(())
}

#[test]
fn an_ended_run_is_gone_and_cannot_be_stopped_or_beat() -> Result<(), Box<dyn Error>> {
    let site = site("ended")?;
    let ended = write(&site, |ledger| {
        ledger.start_run(&run("a", 100, 130), 100)?;
        Ok([ledger.end_run("a")?, ledger.end_run("a")?, ledger.stop_run("a", 110)?])
    })?;
    assert_eq!(ended, [true, false, false]);
    assert_eq!(write(&site, |ledger| ledger.beat_run("a", 140))?, None);
    let stale = write(&site, |ledger| {
        ledger.start_run(&run("b", 100, 130), 100)?;
        ledger.stop_run("b", 130)
    })?;
    assert!(!stale);
    Ok(())
}
