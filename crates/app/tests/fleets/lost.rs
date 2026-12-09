use std::error::Error;

use hypha_app::{Arguments, Call, Counted, DRIVE, Setting, beat, begin, cycle, perform, reclaim, reclaimed, tick};
use hypha_domain::kinds::Kind;
use hypha_domain::planning::PLAN;
use hypha_domain::relations::Relation;
use hypha_domain::render::runs::{LOST_AFTER_SECONDS, RUN_SECONDS};
use hypha_domain::schedule::Tick;
use hypha_domain::statuses::Status;
use hypha_domain::values::{Job, Lease, Link, Node};
use hypha_store::{busy, find, read, write};
use std::sync::Barrier;
use std::thread;

use super::{Fleet, driven, goal, limits, task};
use crate::common::{NOW, claim, project, seed};

pub const LOST_AT: i64 = NOW + RUN_SECONDS + LOST_AFTER_SECONDS + 1;

pub fn standing(setting: &Setting, name: &str, profile: &str, node: &str) -> Result<(), Box<dyn Error>> {
    begin(setting, name, "agent", NOW)?;
    let site = find(&setting.directory)?;
    write(&site, |ledger| ledger.start_job(&Job::new(name, profile, node, NOW)))?;
    Ok(())
}

fn ended(setting: &Setting, name: &str, profile: &str, result: &str) -> Result<(), Box<dyn Error>> {
    let site = find(&setting.directory)?;
    write(&site, |ledger| {
        let started = Job::new(name, profile, "t-0001", NOW);
        let job = Job {
            n: ledger.start_job(&started)?,
            ended_at: NOW + 1,
            result: result.to_owned(),
            ..started
        };
        ledger.end_job(&job)
    })?;
    Ok(())
}

pub fn rested(setting: &Setting) -> Result<(), Box<dyn Error>> {
    let site = find(&setting.directory)?;
    write(&site, |ledger| {
        let seq = ledger.newest()?;
        let held = Lease {
            name: PLAN.to_owned(),
            owner: "a0".to_owned(),
            until: NOW - 1,
            seq,
        };
        ledger.take_lease(&held, NOW)
    })?;
    Ok(())
}

pub fn held(setting: &Setting, name: &str, node: &str) -> Result<(), Box<dyn Error>> {
    goal(setting, "g-0001")?;
    task(setting, "t-0001")?;
    let site = find(&setting.directory)?;
    write(&site, |ledger| {
        ledger.insert_link(&Link::new("t-0001", Relation::PartOf, "g-0001"))
    })?;
    driven(setting, NOW, 1, 10)?;
    standing(setting, name, "work", node)?;
    claim(setting, "t-0001", name, 0, NOW + 900)?;
    rested(setting)
}

fn node(setting: &Setting, id: &str) -> Result<Node, Box<dyn Error>> {
    let site = find(&setting.directory)?;
    Ok(read(&site, |ledger| ledger.node(id))?.ok_or("no such node")?)
}

fn jobs(setting: &Setting) -> Result<Vec<Job>, Box<dyn Error>> {
    let site = find(&setting.directory)?;
    Ok(read(&site, |ledger| ledger.jobs_recent(100))?)
}

pub fn cycled(setting: &Setting, now: i64, fleet: &mut Fleet) -> Result<Option<String>, Box<dyn Error>> {
    Ok(cycle(setting, now, "/bin/hypha", fleet, &mut Counted::default())?)
}

#[test]
fn a_run_whose_beat_lapsed_for_good_hands_its_task_back_and_the_cycle_starts_the_next_run() -> Result<(), Box<dyn Error>>
{
    let setting = project("lost-work")?;
    held(&setting, "a1", "t-0001")?;
    let mut fleet = Fleet::default();
    assert_eq!(
        cycled(&setting, LOST_AT, &mut fleet)?.as_deref(),
        Some("a1's run stopped before it was settled: t-0001 is open again; started a2")
    );
    assert_eq!(fleet.started.len(), 1);
    let freed = node(&setting, "t-0001")?;
    assert_eq!((freed.status, freed.claim), (Status::Open, None));
    let kept = jobs(&setting)?;
    let [lost] = kept.as_slice() else {
        return Err("the run kept more or less than one job".into());
    };
    assert_eq!((lost.result.as_str(), lost.ended_at), ("lost", LOST_AT));
    assert!(lost.ending.contains("before Hypha settled it"), "{}", lost.ending);
    let site = find(&setting.directory)?;
    assert_eq!(read(&site, |ledger| ledger.runs(0))?, []);
    let checkpoints = read(&site, |ledger| ledger.checkpoints("t-0001"))?;
    assert_eq!(checkpoints.len(), 1);
    Ok(())
}

#[test]
fn a_run_lapsed_by_no_more_than_the_margin_is_left_alone() -> Result<(), Box<dyn Error>> {
    let setting = project("lost-margin")?;
    held(&setting, "a1", "t-0001")?;
    let mut fleet = Fleet::default();
    let said = cycled(&setting, LOST_AT - 1, &mut fleet)?.ok_or("nothing was said")?;
    assert!(
        said.starts_with("waits for you: t-0001 is held by a1, whose run went quiet: Hypha takes it back about 90 s after its last beat, "),
        "{said}"
    );
    assert_eq!(fleet.started.len(), 0);
    assert_eq!(node(&setting, "t-0001")?.status, Status::Claimed);
    assert_eq!(jobs(&setting)?.iter().map(|job| job.ended_at).collect::<Vec<_>>(), [0]);
    let site = find(&setting.directory)?;
    assert_eq!(read(&site, |ledger| ledger.runs(0))?.len(), 1);
    Ok(())
}

#[test]
fn a_planner_that_was_lost_gives_the_planning_turn_back() -> Result<(), Box<dyn Error>> {
    let setting = project("lost-plan")?;
    goal(&setting, "g-0001")?;
    driven(&setting, NOW, 1, 10)?;
    standing(&setting, "a1", "plan", "")?;
    let site = find(&setting.directory)?;
    let taken = Lease {
        name: PLAN.to_owned(),
        owner: "a1".to_owned(),
        until: LOST_AT + 500,
        seq: 0,
    };
    write(&site, |ledger| ledger.take_lease(&taken, NOW))?;
    let mut fleet = Fleet::default();
    assert_eq!(
        cycled(&setting, LOST_AT, &mut fleet)?.as_deref(),
        Some("a1's run stopped before it was settled: planning is free again; started a2")
    );
    assert_eq!(read(&site, |ledger| ledger.lease(PLAN))?, None);
    let kept = jobs(&setting)?;
    assert_eq!(kept.iter().map(|job| job.result.as_str()).collect::<Vec<_>>(), ["lost"]);
    Ok(())
}

#[test]
fn a_paused_project_still_takes_back_the_planning_turn_of_a_lost_planner_and_starts_nobody()
-> Result<(), Box<dyn Error>> {
    let setting = project("lost-plan-paused")?;
    goal(&setting, "g-0001")?;
    driven(&setting, NOW, 1, 10)?;
    standing(&setting, "a1", "plan", "")?;
    let site = find(&setting.directory)?;
    let taken = Lease {
        name: PLAN.to_owned(),
        owner: "a1".to_owned(),
        until: LOST_AT + 500,
        seq: 0,
    };
    write(&site, |ledger| ledger.take_lease(&taken, NOW))?;
    let pause = Arguments::default().with("pause", true);
    perform(&DRIVE, &Call::new(setting.clone(), NOW + 1, 3, pause))?;
    let mut fleet = Fleet::default();
    assert_eq!(
        cycled(&setting, LOST_AT, &mut fleet)?.as_deref(),
        Some("a1's run stopped before it was settled: planning is free again")
    );
    assert_eq!(read(&site, |ledger| ledger.lease(PLAN))?, None);
    assert_eq!(fleet.started.len(), 0);
    assert_eq!(cycled(&setting, LOST_AT + 1, &mut fleet)?, None);
    Ok(())
}

#[test]
fn a_lost_run_is_neither_a_silent_run_nor_a_try_of_its_task() -> Result<(), Box<dyn Error>> {
    let setting = project("lost-uncounted")?;
    goal(&setting, "g-0001")?;
    task(&setting, "t-0001")?;
    let site = find(&setting.directory)?;
    write(&site, |ledger| {
        ledger.insert_link(&Link::new("t-0001", Relation::PartOf, "g-0001"))
    })?;
    driven(&setting, NOW, 1, 10)?;
    ended(&setting, "a1", "work", "silent")?;
    ended(&setting, "a2", "work", "silent")?;
    standing(&setting, "a3", "work", "t-0001")?;
    claim(&setting, "t-0001", "a3", 0, NOW + 900)?;
    rested(&setting)?;
    let mut fleet = Fleet::default();
    assert_eq!(
        cycled(&setting, LOST_AT, &mut fleet)?.as_deref(),
        Some("a3's run stopped before it was settled: t-0001 is open again; started a4")
    );
    Ok(())
}

#[test]
fn a_run_that_beats_after_it_was_reclaimed_is_told_to_stop_and_changes_nothing() -> Result<(), Box<dyn Error>> {
    let setting = project("lost-beats")?;
    held(&setting, "a1", "t-0001")?;
    cycled(&setting, LOST_AT, &mut Fleet::default())?;
    assert!(beat(&setting, "a1", LOST_AT + 1)?);
    let site = find(&setting.directory)?;
    assert_eq!(read(&site, |ledger| ledger.runs(0))?, []);
    assert_eq!(node(&setting, "t-0001")?.status, Status::Open);
    Ok(())
}

#[test]
fn a_run_that_died_before_it_had_a_job_still_gives_up_its_claim() -> Result<(), Box<dyn Error>> {
    let setting = project("lost-jobless")?;
    goal(&setting, "g-0001")?;
    task(&setting, "t-0001")?;
    driven(&setting, NOW, 1, 10)?;
    begin(&setting, "a1", "agent", NOW)?;
    claim(&setting, "t-0001", "a1", 0, NOW + 900)?;
    assert_eq!(
        cycled(&setting, LOST_AT, &mut Fleet::default())?.as_deref(),
        Some("a1's run stopped before it was settled: t-0001 is open again; started a1")
    );
    assert_eq!(node(&setting, "t-0001")?.status, Status::Open);
    Ok(())
}

fn reviewed_by(setting: &Setting, result: &str) -> Result<Tick, Box<dyn Error>> {
    let done = Node {
        status: Status::Done,
        ..Node::new("t-0001", Kind::Task, "Parse tables")
    };
    seed(setting, done, "human")?;
    let finding = Node {
        refs: vec!["src/tables.rs#L1".to_owned()],
        ..Node::new("f-0001", Kind::Finding, "Tables parse")
    };
    seed(setting, finding, "c")?;
    let site = find(&setting.directory)?;
    write(&site, |ledger| {
        ledger.insert_link(&Link::new("f-0001", Relation::DerivedFrom, "t-0001"))
    })?;
    ended(setting, "a1", "review", result)?;
    ended(setting, "a2", "review", result)?;
    let limits = limits(1, 10);
    Ok(tick(setting, NOW + 2, NOW, &limits, &mut Counted::default())?)
}

#[test]
fn a_review_that_was_lost_leaves_its_finding_in_the_queue_and_one_that_ended_does_not() -> Result<(), Box<dyn Error>> {
    assert_eq!(
        reviewed_by(&project("lost-review")?, "lost")?,
        Tick::Start(vec!["a3".to_owned()])
    );
    assert_eq!(reviewed_by(&project("lost-reviewed")?, "unreviewed")?, Tick::Still(0));
    Ok(())
}

#[test]
fn a_quiet_run_is_named_in_the_same_words_at_every_beat_so_that_the_server_says_it_once() -> Result<(), Box<dyn Error>>
{
    let setting = project("lost-countdown")?;
    held(&setting, "a1", "t-0001")?;
    let said = cycled(&setting, NOW + RUN_SECONDS + 10, &mut Fleet::default())?.ok_or("nothing was said")?;
    assert!(
        said.contains("t-0001 is held by a1, whose run went quiet: Hypha takes it back about 90 s after its last beat"),
        "{said}"
    );
    let later = cycled(&setting, NOW + RUN_SECONDS + 11, &mut Fleet::default())?.ok_or("nothing was said")?;
    assert_eq!(later, said);
    Ok(())
}

#[test]
fn a_lost_run_already_reclaimed_by_another_server_is_left_alone_without_an_error() -> Result<(), Box<dyn Error>> {
    let setting = project("lost-twice")?;
    held(&setting, "a1", "t-0001")?;
    let site = find(&setting.directory)?;
    let first = reclaim(&site, &setting, "a1", LOST_AT)?;
    assert_eq!(
        first.as_deref(),
        Some("a1's run stopped before it was settled: t-0001 is open again")
    );
    assert_eq!(reclaim(&site, &setting, "a1", LOST_AT)?, None);
    assert_eq!(reclaimed(&setting, LOST_AT)?, Vec::<String>::new());
    assert_eq!(read(&site, |ledger| ledger.checkpoints("t-0001"))?.len(), 1);
    assert_eq!(jobs(&setting)?.len(), 1);
    Ok(())
}

#[test]
fn servers_that_reclaim_the_same_lost_runs_at_once_free_each_task_once_and_fail_only_on_a_busy_store()
-> Result<(), Box<dyn Error>> {
    const SERVERS: usize = 4;
    const RUNS: usize = 6;
    let setting = project("lost-concurrent")?;
    driven(&setting, NOW, 1, 10)?;
    for number in 0..RUNS {
        let (name, id) = (format!("a{number}"), format!("t-{number:04}"));
        task(&setting, &id)?;
        begin(&setting, &name, "agent", NOW)?;
        claim(&setting, &id, &name, 0, NOW + 900)?;
    }
    let barrier = Barrier::new(SERVERS);
    let outcomes = thread::scope(|scope| {
        let servers: Vec<_> = (0..SERVERS)
            .map(|_| {
                scope.spawn(|| {
                    barrier.wait();
                    reclaimed(&setting, LOST_AT)
                })
            })
            .collect();
        servers
            .into_iter()
            .map(|server| server.join().map_err(|_| "a server panicked"))
            .collect::<Result<Vec<_>, _>>()
    })?;
    let site = find(&setting.directory)?;
    let refused: Vec<_> = outcomes.iter().filter_map(|outcome| outcome.as_ref().err()).collect();
    assert!(refused.iter().all(|failure| busy(&site, failure)), "{refused:?}");
    let told: usize = outcomes.iter().flatten().map(Vec::len).sum();
    assert_eq!(told, RUNS);
    assert_eq!(read(&site, |ledger| ledger.runs(0))?, []);
    for number in 0..RUNS {
        let id = format!("t-{number:04}");
        assert_eq!(node(&setting, &id)?.status, Status::Open);
        assert_eq!(read(&site, |ledger| ledger.checkpoints(&id))?.len(), 1, "{id}");
    }
    Ok(())
}

fn lost_then_ready(setting: &Setting, result: &str) -> Result<Tick, Box<dyn Error>> {
    goal(setting, "g-0001")?;
    task(setting, "t-0001")?;
    let site = find(&setting.directory)?;
    write(&site, |ledger| {
        ledger.insert_link(&Link::new("t-0001", Relation::PartOf, "g-0001"))
    })?;
    driven(setting, NOW, 1, 1)?;
    ended(setting, "a1", "work", result)?;
    let limits = super::limits(1, 1);
    Ok(tick(setting, NOW + 2, NOW, &limits, &mut Counted::default())?)
}

#[test]
fn lost_runs_do_not_use_up_the_runs_of_a_start() -> Result<(), Box<dyn Error>> {
    assert_eq!(
        lost_then_ready(&project("lost-unspent")?, "lost")?,
        Tick::Start(vec!["a2".to_owned()])
    );
    assert_eq!(lost_then_ready(&project("lost-spent")?, "returned")?, Tick::Paused);
    Ok(())
}
