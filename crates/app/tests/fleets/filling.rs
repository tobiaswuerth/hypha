use std::error::Error;

use hypha_app::{Counted, begin, tick};
use hypha_domain::kinds::Kind;
use hypha_domain::planning::PLAN;
use hypha_domain::relations::Relation;
use hypha_domain::schedule::Tick;
use hypha_domain::statuses::Status;
use hypha_domain::values::{Job, Lease, Link, Node};
use hypha_store::{find, write};

use super::{goal, limits, start, task};
use crate::common::{NOW, claim, project, seed};
use crate::mess::messy;

pub(super) fn planned(setting: &hypha_app::Setting) -> Result<(), Box<dyn Error>> {
    goal(setting, "g-0001")?;
    task(setting, "t-0001")?;
    let site = find(&setting.directory)?;
    write(&site, |ledger| {
        ledger.insert_link(&Link::new("t-0001", Relation::PartOf, "g-0001"))
    })?;
    Ok(())
}

pub(super) fn rounded(setting: &hypha_app::Setting, result: &str, at: i64) -> Result<(), Box<dyn Error>> {
    let site = find(&setting.directory)?;
    write(&site, |ledger| {
        let mut job = Job::new("p", PLAN, "", at - 1);
        job.n = ledger.start_job(&job)?;
        job.ended_at = at;
        result.clone_into(&mut job.result);
        ledger.end_job(&job)?;
        let round = Lease {
            name: PLAN.to_owned(),
            owner: "p".to_owned(),
            until: at,
            seq: ledger.newest()?,
        };
        ledger.take_lease(&round, at)
    })?;
    Ok(())
}

#[test]
fn a_free_slot_beside_the_runs_gets_a_planner_until_a_round_adds_nothing_and_again_after_news()
-> Result<(), Box<dyn Error>> {
    let setting = project("fill-plan")?;
    planned(&setting)?;
    begin(&setting, "b", "agent", NOW)?;
    assert_eq!(
        tick(&setting, NOW, NOW, &limits(3, 10), &mut Counted::default())?,
        start(&["a1", "a2"]),
        "one slot for the ready task, and the other free one for a planner"
    );
    assert_eq!(
        tick(&setting, NOW, NOW, &limits(2, 10), &mut Counted::default())?,
        start(&["a1"]),
        "no slot is free beyond the ready task"
    );
    rounded(&setting, "unplanned", NOW + 1)?;
    assert_eq!(
        tick(&setting, NOW + 2, NOW, &limits(3, 10), &mut Counted::default())?,
        start(&["a2"]),
        "a round that added nothing is not repeated"
    );
    seed(&setting, Node::new("f-0001", Kind::Finding, "Rows load slowly"), "b")?;
    assert_eq!(
        tick(&setting, NOW + 3, NOW, &limits(3, 10), &mut Counted::default())?,
        start(&["a2"]),
        "a finding alone does not call it back after a round that added nothing"
    );
    seed(
        &setting,
        Node::new("q-0001", Kind::Question, "Which tables first?"),
        "human",
    )?;
    assert_eq!(
        tick(&setting, NOW + 4, NOW, &limits(3, 10), &mut Counted::default())?,
        start(&["a2", "a3"]),
        "a question is news that calls the planner again"
    );
    rounded(&setting, "planned", NOW + 5)?;
    seed(
        &setting,
        Node::new("f-0002", Kind::Finding, "Rows load in batches"),
        "b",
    )?;
    assert_eq!(
        tick(&setting, NOW + 6, NOW, &limits(3, 10), &mut Counted::default())?,
        start(&["a3", "a4"]),
        "after a round that added work, a finding is news enough"
    );
    Ok(())
}

#[test]
fn a_review_waiting_makes_the_project_busy_so_a_finding_alone_calls_no_planner_after_an_empty_round()
-> Result<(), Box<dyn Error>> {
    let setting = project("fill-busy-review")?;
    planned(&setting)?;
    claim(&setting, "t-0001", "z", 0, NOW + 900)?;
    let done = Node {
        status: Status::Done,
        ..Node::new("t-0002", Kind::Task, "Read the headers")
    };
    seed(&setting, done, "human")?;
    rounded(&setting, "unplanned", NOW + 1)?;
    let found = Node {
        refs: vec!["src/headers.rs#L1".to_owned()],
        ..Node::new("f-0001", Kind::Finding, "Headers parse")
    };
    seed(&setting, found, "c")?;
    let site = find(&setting.directory)?;
    write(&site, |ledger| {
        ledger.insert_link(&Link::new("f-0001", Relation::DerivedFrom, "t-0002"))
    })?;
    assert_eq!(
        tick(&setting, NOW + 2, NOW, &limits(3, 10), &mut Counted::default())?,
        start(&["a2"]),
        "only the reviewer starts"
    );
    Ok(())
}

#[test]
fn each_settled_task_with_findings_to_review_gets_a_reviewer_of_its_own() -> Result<(), Box<dyn Error>> {
    let setting = project("fill-reviews")?;
    for (task, finding) in [("t-0001", "f-0001"), ("t-0002", "f-0002"), ("t-0003", "f-0003")] {
        let done = Node {
            status: Status::Done,
            ..Node::new(task, Kind::Task, "Parse tables")
        };
        seed(&setting, done, "human")?;
        let found = Node {
            refs: vec!["src/tables.rs#L1".to_owned()],
            ..Node::new(finding, Kind::Finding, &format!("Tables parse {task}"))
        };
        seed(&setting, found, "c")?;
        let site = find(&setting.directory)?;
        write(&site, |ledger| {
            ledger.insert_link(&Link::new(finding, Relation::DerivedFrom, task))
        })?;
    }
    let second = Node {
        refs: vec!["src/tables.rs#L9".to_owned()],
        ..Node::new("f-0004", Kind::Finding, "Headers parse")
    };
    seed(&setting, second, "c")?;
    let site = find(&setting.directory)?;
    write(&site, |ledger| {
        ledger.insert_link(&Link::new("f-0004", Relation::DerivedFrom, "t-0001"))
    })?;
    assert_eq!(
        tick(&setting, NOW, NOW, &limits(2, 10), &mut Counted::default())?,
        start(&["a1", "a2"])
    );
    assert_eq!(
        tick(&setting, NOW, NOW, &limits(5, 10), &mut Counted::default())?,
        start(&["a1", "a2", "a3"]),
        "a task with two findings is one review"
    );
    Ok(())
}

#[test]
fn a_free_slot_beside_the_runs_tidies_a_mess_of_the_policys_count() -> Result<(), Box<dyn Error>> {
    let setting = project("fill-tidy")?;
    messy(&setting)?;
    begin(&setting, "b", "agent", NOW)?;
    assert_eq!(
        tick(&setting, NOW, NOW, &limits(2, 10), &mut Counted::default())?,
        start(&["a1"])
    );
    assert_eq!(
        tick(&setting, NOW, NOW, &limits(1, 10), &mut Counted::default())?,
        Tick::Rest
    );
    Ok(())
}

#[test]
fn a_goal_without_a_task_gets_its_planner_beside_the_workers_and_a_planned_goal_only_in_a_spare_slot()
-> Result<(), Box<dyn Error>> {
    let setting = project("tick-due")?;
    goal(&setting, "g-0001")?;
    task(&setting, "t-0001")?;
    assert_eq!(
        tick(&setting, NOW, NOW, &limits(3, 10), &mut Counted::default())?,
        start(&["a1", "a2"])
    );
    let site = find(&setting.directory)?;
    write(&site, |ledger| {
        ledger.insert_link(&Link::new("t-0001", Relation::PartOf, "g-0001"))
    })?;
    assert_eq!(
        tick(&setting, NOW, NOW, &limits(1, 10), &mut Counted::default())?,
        start(&["a1"])
    );
    assert_eq!(
        tick(&setting, NOW, NOW, &limits(3, 10), &mut Counted::default())?,
        start(&["a1", "a2"])
    );
    Ok(())
}

#[test]
fn with_every_slot_taken_and_no_run_left_a_goal_without_a_task_pauses_and_a_welcome_planner_rests()
-> Result<(), Box<dyn Error>> {
    let setting = project("tick-due-paused")?;
    goal(&setting, "g-0001")?;
    begin(&setting, "b", "agent", NOW)?;
    assert_eq!(
        tick(&setting, NOW, NOW, &limits(1, 0), &mut Counted::default())?,
        Tick::Paused,
        "a goal without a task is due work, though no slot is free"
    );
    task(&setting, "t-0001")?;
    let site = find(&setting.directory)?;
    write(&site, |ledger| {
        ledger.insert_link(&Link::new("t-0001", Relation::PartOf, "g-0001"))
    })?;
    claim(&setting, "t-0001", "b", 0, NOW + 900)?;
    assert_eq!(
        tick(&setting, NOW, NOW, &limits(1, 0), &mut Counted::default())?,
        Tick::Rest,
        "a planner beside the runs is no due work while no slot is free"
    );
    Ok(())
}

#[test]
fn planning_takes_a_slot_left_free_beside_a_live_run_and_waits_without_one() -> Result<(), Box<dyn Error>> {
    let setting = project("tick-waits")?;
    goal(&setting, "g-0001")?;
    task(&setting, "t-0001")?;
    let site = find(&setting.directory)?;
    write(&site, |ledger| {
        ledger.insert_link(&Link::new("t-0001", Relation::PartOf, "g-0001"))
    })?;
    claim(&setting, "t-0001", "b", 0, NOW + 900)?;
    assert_eq!(
        tick(&setting, NOW, NOW, &limits(2, 10), &mut Counted::default())?,
        start(&["a1"])
    );
    begin(&setting, "b", "agent", NOW)?;
    assert_eq!(
        tick(&setting, NOW, NOW, &limits(2, 10), &mut Counted::default())?,
        start(&["a1"])
    );
    assert_eq!(
        tick(&setting, NOW, NOW, &limits(1, 10), &mut Counted::default())?,
        Tick::Rest
    );
    Ok(())
}
