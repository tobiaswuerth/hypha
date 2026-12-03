mod common;

use std::error::Error;
use std::path::{Path, PathBuf};

use common::{NOW, claim, named, project, seed};
use hypha_app::{Arguments, CLI_LEASE_SECONDS, Call, NEXT, Schedule, Setting, Starter, begin, cycle, perform, tick};
use hypha_domain::answers::Code;
use hypha_domain::kinds::Kind;
use hypha_domain::planning::PLAN_SECONDS;
use hypha_domain::schedule::{Limits, Tick};
use hypha_domain::values::{Job, Node};
use hypha_store::{find, write};
use hypha_testkit::fresh;

fn limits(workers: usize, runs: usize) -> Limits {
    Limits { workers, runs }
}

fn start(names: &[&str]) -> Tick {
    Tick::Start(names.iter().map(|name| (*name).to_owned()).collect())
}

fn task(setting: &Setting, id: &str) -> Result<(), Box<dyn Error>> {
    seed(setting, Node::new(id, Kind::Task, "Parse tables"), "human")
}

#[test]
fn a_tick_starts_a_worker_for_each_ready_task_that_a_free_slot_can_take() -> Result<(), Box<dyn Error>> {
    let setting = project("tick-ready")?;
    assert_eq!(tick(&setting, NOW, NOW, &limits(2, 10))?, Tick::Rest);
    for id in ["t-0001", "t-0002", "t-0003"] {
        task(&setting, id)?;
    }
    assert_eq!(tick(&setting, NOW, NOW, &limits(2, 10))?, start(&["w1", "w2"]));
    assert_eq!(tick(&setting, NOW, NOW, &limits(1, 10))?, start(&["w1"]));
    begin(&setting, "w1", "agent", NOW)?;
    assert_eq!(tick(&setting, NOW, NOW, &limits(2, 10))?, start(&["w2"]));
    assert_eq!(tick(&setting, NOW, NOW, &limits(1, 10))?, Tick::Rest);
    claim(&setting, "t-0001", "w1", 0, NOW + 900)?;
    claim(&setting, "t-0002", "b", 0, NOW + 900)?;
    claim(&setting, "t-0003", "c", 0, NOW + 900)?;
    assert_eq!(tick(&setting, NOW, NOW, &limits(2, 10))?, Tick::Rest);
    Ok(())
}

#[test]
fn with_nothing_ready_one_planner_starts_for_an_open_goal_until_a_round_brought_nothing_new()
-> Result<(), Box<dyn Error>> {
    let setting = project("tick-plan")?;
    seed(
        &setting,
        Node::new("g-0001", Kind::Goal, "Cut the import time"),
        "human",
    )?;
    assert_eq!(tick(&setting, NOW, NOW, &limits(2, 10))?, start(&["w1"]));
    let planning = Call {
        arguments: Arguments::default().with("claim", true),
        ..named(&setting, "b", NOW)
    };
    perform(&NEXT, &planning)?;
    assert_eq!(tick(&setting, NOW + 1, NOW, &limits(2, 10))?, Tick::Rest);
    assert_eq!(tick(&setting, NOW + PLAN_SECONDS + 1, NOW, &limits(2, 10))?, Tick::Rest);
    Ok(())
}

#[test]
fn a_goal_without_an_open_task_gets_its_planner_beside_the_workers() -> Result<(), Box<dyn Error>> {
    let setting = project("tick-due")?;
    seed(
        &setting,
        Node::new("g-0001", Kind::Goal, "Cut the import time"),
        "human",
    )?;
    task(&setting, "t-0001")?;
    assert_eq!(tick(&setting, NOW, NOW, &limits(3, 10))?, start(&["w1", "w2"]));
    Ok(())
}

fn ran(setting: &Setting, started_at: i64) -> Result<(), Box<dyn Error>> {
    let site = find(&setting.directory)?;
    let job = Job {
        n: 0,
        name: "w1".to_owned(),
        profile: "work".to_owned(),
        node: "t-0001".to_owned(),
        started_at,
        ended_at: 0,
        ending: String::new(),
        result: String::new(),
    };
    write(&site, |ledger| ledger.start_job(&job))?;
    Ok(())
}

#[test]
fn the_scheduler_pauses_once_the_runs_since_its_start_are_spent() -> Result<(), Box<dyn Error>> {
    let setting = project("tick-spent")?;
    task(&setting, "t-0001")?;
    for started_at in [NOW - 5, NOW + 1, NOW + 2] {
        ran(&setting, started_at)?;
    }
    assert_eq!(tick(&setting, NOW + 3, NOW, &limits(1, 2))?, Tick::Paused);
    assert_eq!(tick(&setting, NOW + 3, NOW, &limits(1, 3))?, start(&["w1"]));
    Ok(())
}

#[test]
fn a_tick_outside_a_project_fails_as_missing() -> Result<(), Box<dyn Error>> {
    let setting = Setting {
        directory: fresh!("tick-nowhere")?,
        agent: None,
        lease: CLI_LEASE_SECONDS,
    };
    let failure = tick(&setting, NOW, NOW, &limits(1, 10))
        .err()
        .ok_or("ticked without a project")?;
    assert_eq!(failure.code, Code::Missing);
    Ok(())
}

#[derive(Default)]
struct Fleet {
    started: Vec<(Vec<String>, PathBuf)>,
    reaped: usize,
    broken: bool,
}

impl Starter for Fleet {
    fn start(&mut self, argv: &[String], folder: &Path) -> Result<(), String> {
        if self.broken && argv.contains(&"w2".to_owned()) {
            return Err("no such program".to_owned());
        }
        self.started.push((argv.to_vec(), folder.to_path_buf()));
        Ok(())
    }

    fn reap(&mut self) {
        self.reaped += 1;
    }
}

fn plan(workers: usize, runs: usize) -> Schedule {
    Schedule {
        workers,
        runs,
        since: NOW,
        hypha: "/bin/hypha".to_owned(),
        command: vec!["agent".to_owned(), "{brief}".to_owned()],
    }
}

#[test]
fn a_cycle_reaps_starts_hypha_work_in_the_project_for_each_slot_and_says_so() -> Result<(), Box<dyn Error>> {
    let setting = project("cycle-starts")?;
    task(&setting, "t-0001")?;
    task(&setting, "t-0002")?;
    let mut fleet = Fleet::default();
    let mut last = String::new();
    assert_eq!(
        cycle(&setting, NOW, &plan(2, 10), &mut fleet, &mut last).as_deref(),
        Some("hypha serve: started w1, w2\n")
    );
    let argv: Vec<String> = ["/bin/hypha", "work", "w1", "--", "agent", "{brief}"]
        .map(str::to_owned)
        .to_vec();
    assert_eq!(fleet.started.first(), Some(&(argv, setting.directory.clone())));
    assert_eq!((fleet.started.len(), fleet.reaped), (2, 1));
    claim(&setting, "t-0001", "w1", 0, NOW + 900)?;
    claim(&setting, "t-0002", "w2", 0, NOW + 900)?;
    assert_eq!(cycle(&setting, NOW, &plan(2, 10), &mut fleet, &mut last), None);
    assert_eq!(fleet.reaped, 2);
    Ok(())
}

#[test]
fn a_worker_that_does_not_start_is_named_beside_those_that_did() -> Result<(), Box<dyn Error>> {
    let setting = project("cycle-broken")?;
    task(&setting, "t-0001")?;
    task(&setting, "t-0002")?;
    let mut fleet = Fleet {
        broken: true,
        ..Fleet::default()
    };
    let mut last = String::new();
    assert_eq!(
        cycle(&setting, NOW, &plan(2, 10), &mut fleet, &mut last).as_deref(),
        Some("hypha serve: started w1\nhypha serve: w2 did not start: no such program\n")
    );
    begin(&setting, "w1", "agent", NOW)?;
    assert_eq!(
        cycle(&setting, NOW, &plan(2, 10), &mut fleet, &mut last).as_deref(),
        Some("hypha serve: w2 did not start: no such program\n")
    );
    Ok(())
}

#[test]
fn a_pause_and_a_failure_are_said_once_until_something_else_happens() -> Result<(), Box<dyn Error>> {
    let setting = project("cycle-notices")?;
    task(&setting, "t-0001")?;
    ran(&setting, NOW + 1)?;
    let mut fleet = Fleet::default();
    let mut last = String::new();
    let paused = cycle(&setting, NOW + 2, &plan(1, 1), &mut fleet, &mut last).ok_or("no pause was said")?;
    assert!(
        paused.starts_with("hypha serve: paused after 1 runs, with work left: "),
        "{paused}"
    );
    assert_eq!(cycle(&setting, NOW + 3, &plan(1, 1), &mut fleet, &mut last), None);
    assert_eq!(
        cycle(&setting, NOW + 3, &plan(1, 5), &mut fleet, &mut last).as_deref(),
        Some("hypha serve: started w1\n")
    );
    assert_eq!(
        cycle(&setting, NOW + 4, &plan(1, 1), &mut fleet, &mut last),
        Some(paused)
    );
    let nowhere = Setting {
        directory: fresh!("cycle-nowhere")?,
        ..setting
    };
    let failed = cycle(&nowhere, NOW, &plan(1, 5), &mut fleet, &mut last).ok_or("no failure was said")?;
    assert!(failed.starts_with("hypha serve: no project in "), "{failed}");
    assert!(failed.ends_with(" [missing]\n"), "{failed}");
    assert_eq!(cycle(&nowhere, NOW, &plan(1, 5), &mut fleet, &mut last), None);
    Ok(())
}
