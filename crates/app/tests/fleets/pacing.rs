use std::error::Error;

use hypha_app::{Counted, FIND, Setting, begin, perform, tick};
use hypha_domain::kinds::Kind;
use hypha_domain::relations::Relation;
use hypha_domain::schedule::Tick;
use hypha_domain::statuses::Status;
use hypha_domain::values::{Change, Link, Node, Operation};
use hypha_store::{find, write};

use super::filling::{planned, rounded};
use super::{goal, limits, start, task};
use crate::common::{NOW, claim, named, project, seed};

fn found(setting: &Setting, id: &str) -> Result<(), Box<dyn Error>> {
    let finding = Node {
        refs: vec!["src/rows.rs#L1".to_owned()],
        ..Node::new(id, Kind::Finding, "Rows load slowly")
    };
    seed(setting, finding, "z")
}

fn finished(setting: &Setting, id: &str) -> Result<(), Box<dyn Error>> {
    let site = find(&setting.directory)?;
    write(&site, |ledger| {
        ledger.set_status(id, Status::Done, NOW)?;
        ledger.append(&Change {
            seq: 0,
            at: NOW,
            actor: "z".to_owned(),
            entity: id.to_owned(),
            operation: Operation::Status,
            detail: "claimed -> done".to_owned(),
        })
    })?;
    Ok(())
}

fn reviewable(setting: &Setting, task: &str, finding: &str) -> Result<(), Box<dyn Error>> {
    let done = Node {
        status: Status::Done,
        ..Node::new(task, Kind::Task, "Parse tables")
    };
    seed(setting, done, "human")?;
    found(setting, finding)?;
    let site = find(&setting.directory)?;
    write(&site, |ledger| {
        ledger.insert_link(&Link::new(finding, Relation::DerivedFrom, task))
    })?;
    Ok(())
}

#[test]
fn a_round_that_added_work_is_followed_by_a_planner_in_a_free_slot_without_news_and_one_that_added_nothing_is_not()
-> Result<(), Box<dyn Error>> {
    let setting = project("pace-refill")?;
    planned(&setting)?;
    claim(&setting, "t-0001", "b", 0, NOW + 900)?;
    begin(&setting, "b", "agent", NOW)?;
    rounded(&setting, "planned", NOW + 1)?;
    assert_eq!(
        tick(&setting, NOW + 2, NOW, &limits(3, 10), &mut Counted::default())?,
        start(&["a2"]),
        "the slot that the running task leaves free plans on"
    );
    assert_eq!(
        tick(&setting, NOW + 2, NOW, &limits(1, 10), &mut Counted::default())?,
        Tick::Rest
    );
    rounded(&setting, "unplanned", NOW + 3)?;
    assert_eq!(
        tick(&setting, NOW + 4, NOW, &limits(3, 10), &mut Counted::default())?,
        Tick::Rest
    );
    Ok(())
}

#[test]
fn after_a_round_that_added_nothing_a_finding_calls_no_planner_into_a_quiet_project() -> Result<(), Box<dyn Error>> {
    let setting = project("pace-quiet")?;
    planned(&setting)?;
    claim(&setting, "t-0001", "z", 0, NOW + 900)?;
    rounded(&setting, "unplanned", NOW + 1)?;
    found(&setting, "f-0001")?;
    assert_eq!(
        tick(&setting, NOW + 2, NOW, &limits(3, 10), &mut Counted::default())?,
        Tick::Still(1)
    );
    Ok(())
}

#[test]
fn a_goal_settled_after_a_round_that_added_nothing_gets_a_round_that_sees_it_settled() -> Result<(), Box<dyn Error>> {
    let setting = project("pace-settled")?;
    planned(&setting)?;
    claim(&setting, "t-0001", "z", 0, NOW + 900)?;
    rounded(&setting, "unplanned", NOW + 1)?;
    finished(&setting, "t-0001")?;
    assert_eq!(
        tick(&setting, NOW + 2, NOW, &limits(3, 10), &mut Counted::default())?,
        start(&["a2"])
    );
    Ok(())
}

#[test]
fn a_settled_goal_after_its_two_rounds_is_not_planned_again_on_findings_of_other_work() -> Result<(), Box<dyn Error>> {
    let setting = project("pace-unmet")?;
    planned(&setting)?;
    finished(&setting, "t-0001")?;
    rounded(&setting, "unplanned", NOW + 1)?;
    rounded(&setting, "unplanned", NOW + 2)?;
    goal(&setting, "g-0002")?;
    task(&setting, "t-0002")?;
    let site = find(&setting.directory)?;
    write(&site, |ledger| {
        ledger.insert_link(&Link::new("t-0002", Relation::PartOf, "g-0002"))
    })?;
    claim(&setting, "t-0002", "z", 0, NOW + 900)?;
    rounded(&setting, "unplanned", NOW + 3)?;
    found(&setting, "f-0001")?;
    assert_eq!(
        tick(&setting, NOW + 4, NOW, &limits(3, 10), &mut Counted::default())?,
        Tick::Still(2)
    );
    Ok(())
}

#[test]
fn findings_of_tasks_whose_goals_are_all_met_or_dropped_call_no_reviewer_and_those_of_a_loose_task_do()
-> Result<(), Box<dyn Error>> {
    let setting = project("pace-closed")?;
    for (id, status) in [("g-0001", Status::Met), ("g-0002", Status::Dropped)] {
        let ended = Node {
            status,
            ..Node::new(id, Kind::Goal, "Cut the import time")
        };
        seed(&setting, ended, "human")?;
    }
    reviewable(&setting, "t-0001", "f-0001")?;
    let site = find(&setting.directory)?;
    write(&site, |ledger| {
        ledger.insert_link(&Link::new("t-0001", Relation::PartOf, "g-0001"))?;
        ledger.insert_link(&Link::new("t-0001", Relation::PartOf, "g-0002"))
    })?;
    assert_eq!(
        tick(&setting, NOW, NOW, &limits(3, 10), &mut Counted::default())?,
        Tick::Still(0)
    );
    reviewable(&setting, "t-0002", "f-0002")?;
    assert_eq!(
        tick(&setting, NOW, NOW, &limits(3, 10), &mut Counted::default())?,
        start(&["a1"])
    );
    let dropped = Node {
        status: Status::Dropped,
        ..Node::new("t-0004", Kind::Task, "Parse cells")
    };
    seed(&setting, dropped, "human")?;
    reviewable(&setting, "t-0003", "f-0003")?;
    write(&site, |ledger| {
        ledger.insert_link(&Link::new("t-0003", Relation::PartOf, "t-0004"))
    })?;
    assert_eq!(
        tick(&setting, NOW, NOW, &limits(3, 10), &mut Counted::default())?,
        start(&["a1", "a2"]),
        "only goals that are met or dropped end the reviews, not a dropped task above"
    );
    Ok(())
}

#[test]
fn two_findings_of_one_settled_task_call_one_reviewer() -> Result<(), Box<dyn Error>> {
    let setting = project("pace-one-task")?;
    reviewable(&setting, "t-0001", "f-0001")?;
    found(&setting, "f-0002")?;
    write(&find(&setting.directory)?, |ledger| {
        ledger.insert_link(&Link::new("f-0002", Relation::DerivedFrom, "t-0001"))
    })?;
    assert_eq!(
        tick(&setting, NOW, NOW, &limits(3, 10), &mut Counted::default())?,
        start(&["a1"])
    );
    Ok(())
}

#[test]
fn no_more_runs_start_than_the_silent_limit_allows_before_one_of_them_calls_hypha() -> Result<(), Box<dyn Error>> {
    let setting = project("pace-silent")?;
    for id in ["t-0001", "t-0002", "t-0003", "t-0004", "t-0005"] {
        task(&setting, id)?;
    }
    assert_eq!(
        tick(&setting, NOW, NOW, &limits(5, 10), &mut Counted::default())?,
        start(&["a1", "a2", "a3"])
    );
    for name in ["a1", "a2", "a3"] {
        begin(&setting, name, "agent", NOW)?;
    }
    assert_eq!(
        tick(&setting, NOW, NOW, &limits(5, 10), &mut Counted::default())?,
        Tick::Rest
    );
    perform(&FIND, &named(&setting, "a1", NOW))?;
    assert_eq!(
        tick(&setting, NOW, NOW, &limits(5, 10), &mut Counted::default())?,
        start(&["a4"])
    );
    Ok(())
}
