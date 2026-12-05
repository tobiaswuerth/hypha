use std::error::Error;

use hypha_app::{
    Arguments, CLI_LEASE_SECONDS, Call, INIT, Setting, Spawned, attach, begin, descendants, finish, perform, processes,
};
use hypha_domain::render::runs::RUN_SECONDS;
use hypha_domain::values::Job;
use hypha_store::{find, write};
use hypha_testkit::fresh;

const NOW: i64 = 100_000;
const PID: u32 = 4242;

fn project(name: &str) -> Result<Setting, Box<dyn Error>> {
    let setting = Setting {
        directory: fresh!(name)?,
        agent: None,
        role: None,
        lease: CLI_LEASE_SECONDS,
    };
    perform(&INIT, &Call::new(setting.clone(), NOW, 1, Arguments::default()))?;
    Ok(setting)
}

fn spawned(pid: u32, parent: u32, name: &str) -> Spawned {
    Spawned {
        pid,
        parent,
        name: name.to_owned(),
        seconds: u64::from(pid),
    }
}

fn listing(pid: u32) -> Vec<Spawned> {
    vec![spawned(pid, 1, "agent")]
}

fn pids(found: &[Spawned]) -> Vec<u32> {
    found.iter().map(|one| one.pid).collect()
}

fn job(setting: &Setting, name: &str) -> Result<i64, Box<dyn Error>> {
    let site = find(&setting.directory)?;
    let started = Job {
        n: 0,
        name: name.to_owned(),
        profile: "work".to_owned(),
        node: String::new(),
        started_at: NOW,
        ended_at: 0,
        ending: String::new(),
        result: String::new(),
    };
    Ok(write(&site, |ledger| ledger.start_job(&started))?)
}

#[test]
fn the_descendants_of_a_process_are_it_and_its_children_and_theirs_by_pid() {
    let all = [
        spawned(1, 0, "init"),
        spawned(10, 1, "agent"),
        spawned(30, 10, "build"),
        spawned(20, 10, "shell"),
        spawned(40, 30, "compiler"),
        spawned(11, 1, "other"),
        spawned(50, 2, "stranger"),
    ];
    assert_eq!(pids(&descendants(10, &all)), [10, 20, 30, 40]);
    assert_eq!(descendants(10, &all).first(), Some(&spawned(10, 1, "agent")));
    assert_eq!(pids(&descendants(40, &all)), [40]);
    assert_eq!(descendants(99, &all), []);
    assert_eq!(descendants(10, &[]), []);
}

#[test]
fn a_process_that_names_itself_or_its_child_as_parent_is_listed_once() {
    let cycle = [spawned(70, 71, "left"), spawned(71, 70, "right")];
    assert_eq!(pids(&descendants(70, &cycle)), [70, 71]);
    assert_eq!(pids(&descendants(60, &[spawned(60, 60, "loop")])), [60]);
}

#[test]
fn a_live_job_lists_the_processes_of_the_command_its_run_recorded() -> Result<(), Box<dyn Error>> {
    let setting = project("processes-live")?;
    let n = job(&setting, "a")?;
    begin(&setting, "a", "agent", NOW)?;
    assert_eq!(processes(&setting.directory, n, NOW + 1, listing)?, []);
    attach(&setting, "a", PID)?;
    assert_eq!(
        processes(&setting.directory, n, NOW + 1, listing)?,
        [spawned(PID, 1, "agent")]
    );
    assert_eq!(processes(&setting.directory, n, NOW + RUN_SECONDS, listing)?, []);
    assert_eq!(processes(&setting.directory, n + 1, NOW + 1, listing)?, []);
    finish(&setting, "a")?;
    assert_eq!(processes(&setting.directory, n, NOW + 1, listing)?, []);
    Ok(())
}

#[test]
fn an_ended_job_lists_no_processes_while_its_name_still_runs() -> Result<(), Box<dyn Error>> {
    let setting = project("processes-ended")?;
    let n = job(&setting, "a")?;
    begin(&setting, "a", "agent", NOW)?;
    attach(&setting, "a", PID)?;
    let site = find(&setting.directory)?;
    let closed = Job {
        n,
        name: "a".to_owned(),
        profile: "work".to_owned(),
        node: String::new(),
        started_at: NOW,
        ended_at: NOW + 5,
        ending: "a ended with exit code 0".to_owned(),
        result: "nothing".to_owned(),
    };
    write(&site, |ledger| ledger.end_job(&closed))?;
    assert_eq!(processes(&setting.directory, n, NOW + 6, listing)?, []);
    Ok(())
}
