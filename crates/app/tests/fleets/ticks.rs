use std::error::Error;

use hypha_app::{Arguments, Call, Counted, NEXT, Setting, begin, perform, tick};
use hypha_domain::answers::Code;
use hypha_domain::kinds::Kind;
use hypha_domain::policy::{Key, USUAL};
use hypha_domain::relations::Relation;
use hypha_domain::schedule::{Limits, Tick};
use hypha_domain::statuses::Status;
use hypha_domain::values::{Job, Link, Node};
use hypha_store::{find, write};
use hypha_testkit::fresh;

use super::{driven, goal, limits, ran, start, task};
use crate::common::{NOW, claim, named, project, seed};
use crate::mess::messy;
use crate::twins::{twins, unlogged};

const PLAN_SECONDS: i64 = 600;

#[test]
fn a_tick_starts_an_agent_for_each_ready_task_that_a_free_slot_can_take() -> Result<(), Box<dyn Error>> {
    let setting = project("tick-ready")?;
    assert_eq!(
        tick(&setting, NOW, NOW, &limits(2, 10), &mut Counted::default())?,
        Tick::Still(0)
    );
    for id in ["t-0001", "t-0002", "t-0003"] {
        task(&setting, id)?;
    }
    assert_eq!(
        tick(&setting, NOW, NOW, &limits(2, 10), &mut Counted::default())?,
        start(&["a1", "a2"])
    );
    assert_eq!(
        tick(&setting, NOW, NOW, &limits(1, 10), &mut Counted::default())?,
        start(&["a1"])
    );
    begin(&setting, "a1", "agent", NOW)?;
    assert_eq!(
        tick(&setting, NOW, NOW, &limits(2, 10), &mut Counted::default())?,
        start(&["a2"])
    );
    assert_eq!(
        tick(&setting, NOW, NOW, &limits(1, 10), &mut Counted::default())?,
        Tick::Rest
    );
    claim(&setting, "t-0001", "a1", 0, NOW + 900)?;
    claim(&setting, "t-0002", "b", 0, NOW + 900)?;
    claim(&setting, "t-0003", "c", 0, NOW + 900)?;
    assert_eq!(
        tick(&setting, NOW, NOW, &limits(2, 10), &mut Counted::default())?,
        Tick::Rest
    );
    Ok(())
}

#[test]
fn an_agent_is_named_after_the_number_of_jobs_kept_so_far() -> Result<(), Box<dyn Error>> {
    let setting = project("tick-names")?;
    task(&setting, "t-0001")?;
    ran(&setting, NOW - 100)?;
    ran(&setting, NOW - 90)?;
    assert_eq!(
        tick(&setting, NOW, NOW, &limits(1, 10), &mut Counted::default())?,
        start(&["a3"])
    );
    Ok(())
}

#[test]
fn with_nothing_else_to_do_one_planner_starts_for_an_open_goal() -> Result<(), Box<dyn Error>> {
    let setting = project("tick-plan")?;
    goal(&setting, "g-0001")?;
    assert_eq!(
        tick(&setting, NOW, NOW, &limits(2, 10), &mut Counted::default())?,
        start(&["a1"])
    );
    Ok(())
}

#[test]
fn a_goal_without_a_task_gets_its_planner_beside_the_workers_but_a_planned_goal_does_not() -> Result<(), Box<dyn Error>>
{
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
        tick(&setting, NOW, NOW, &limits(3, 10), &mut Counted::default())?,
        start(&["a1"])
    );
    Ok(())
}

#[test]
fn planning_waits_while_an_agent_runs_or_another_holds_the_turn() -> Result<(), Box<dyn Error>> {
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
        Tick::Rest
    );
    Ok(())
}

#[test]
fn a_planning_lease_of_another_agent_holds_the_planner_back_until_it_lapses() -> Result<(), Box<dyn Error>> {
    let setting = project("tick-lease")?;
    goal(&setting, "g-0001")?;
    let planning = Call {
        arguments: Arguments::default().with("claim", true),
        ..named(&setting, "b", NOW)
    };
    perform(&NEXT, &planning)?;
    assert_eq!(
        tick(&setting, NOW, NOW, &limits(2, 10), &mut Counted::default())?,
        Tick::Still(1)
    );
    assert_eq!(
        tick(
            &setting,
            NOW + PLAN_SECONDS + 1,
            NOW,
            &limits(2, 10),
            &mut Counted::default()
        )?,
        Tick::Still(1)
    );
    Ok(())
}

#[test]
fn a_finding_of_a_settled_task_calls_a_reviewer_beside_the_workers() -> Result<(), Box<dyn Error>> {
    let setting = project("tick-review")?;
    let done = Node {
        status: Status::Done,
        ..Node::new("t-0001", Kind::Task, "Parse tables")
    };
    seed(&setting, done, "human")?;
    let finding = Node {
        refs: vec!["src/tables.rs#L1".to_owned()],
        ..Node::new("f-0001", Kind::Finding, "Tables parse")
    };
    seed(&setting, finding, "c")?;
    let site = find(&setting.directory)?;
    write(&site, |ledger| {
        ledger.insert_link(&Link::new("f-0001", Relation::DerivedFrom, "t-0001"))
    })?;
    assert_eq!(
        tick(&setting, NOW, NOW, &limits(2, 10), &mut Counted::default())?,
        start(&["a1"])
    );
    task(&setting, "t-0002")?;
    assert_eq!(
        tick(&setting, NOW, NOW, &limits(3, 10), &mut Counted::default())?,
        start(&["a1", "a2"])
    );
    begin(&setting, "a1", "agent", NOW)?;
    assert_eq!(
        tick(&setting, NOW, NOW, &limits(3, 10), &mut Counted::default())?,
        start(&["a2", "a3"])
    );
    Ok(())
}

#[test]
fn the_scheduler_pauses_once_the_runs_since_its_start_are_spent() -> Result<(), Box<dyn Error>> {
    let setting = project("tick-spent")?;
    task(&setting, "t-0001")?;
    for started_at in [NOW - 5, NOW + 1, NOW + 2] {
        ran(&setting, started_at)?;
    }
    assert_eq!(
        tick(&setting, NOW + 3, NOW, &limits(1, 2), &mut Counted::default())?,
        Tick::Paused
    );
    assert_eq!(
        tick(&setting, NOW + 3, NOW, &limits(1, 3), &mut Counted::default())?,
        start(&["a4"])
    );
    Ok(())
}

#[test]
fn a_tick_outside_a_project_fails_as_missing() -> Result<(), Box<dyn Error>> {
    let setting = Setting {
        directory: fresh!("tick-nowhere")?,
        ..project("tick-elsewhere")?
    };
    let failure = tick(&setting, NOW, NOW, &limits(1, 10), &mut Counted::default())
        .err()
        .ok_or("ticked without a project")?;
    assert_eq!(failure.code, Code::Missing);
    Ok(())
}

#[test]
fn a_mess_calls_one_tidy_run_only_when_nothing_else_is_due_and_nobody_runs() -> Result<(), Box<dyn Error>> {
    let setting = project("tick-tidy")?;
    messy(&setting)?;
    assert_eq!(
        tick(&setting, NOW, NOW, &limits(2, 10), &mut Counted::default())?,
        start(&["a1"])
    );
    begin(&setting, "a1", "agent", NOW)?;
    assert_eq!(
        tick(&setting, NOW, NOW, &limits(2, 10), &mut Counted::default())?,
        Tick::Rest
    );
    Ok(())
}

#[test]
fn a_ready_task_or_a_plan_that_is_due_comes_before_a_tidy_run() -> Result<(), Box<dyn Error>> {
    let setting = project("tick-tidy-last")?;
    messy(&setting)?;
    task(&setting, "t-0009")?;
    assert_eq!(
        tick(&setting, NOW, NOW, &limits(3, 10), &mut Counted::default())?,
        start(&["a1"])
    );
    goal(&setting, "g-0002")?;
    assert_eq!(
        tick(&setting, NOW, NOW, &limits(3, 10), &mut Counted::default())?,
        start(&["a1", "a2"])
    );
    Ok(())
}

#[test]
fn a_tidy_run_that_ended_waits_for_a_change_of_the_graph_and_five_items() -> Result<(), Box<dyn Error>> {
    let setting = project("tick-tidied")?;
    messy(&setting)?;
    let site = find(&setting.directory)?;
    write(&site, |ledger| {
        let mut job = Job::new("a1", "tidy", "", NOW);
        job.n = ledger.start_job(&job)?;
        job.ended_at = NOW + 1;
        ledger.end_job(&job).map(|_| ())
    })?;
    assert_eq!(
        tick(&setting, NOW + 2, NOW, &limits(2, 10), &mut Counted::default())?,
        Tick::Still(0)
    );
    seed(&setting, Node::new("f-0009", Kind::Finding, "Cells escape"), "c")?;
    assert_eq!(
        tick(&setting, NOW + 2, NOW, &limits(2, 10), &mut Counted::default())?,
        start(&["a2"])
    );
    Ok(())
}

#[test]
fn fewer_than_five_items_call_no_tidy_run() -> Result<(), Box<dyn Error>> {
    let setting = project("tick-few")?;
    for (id, title) in [("f-0001", "Tables parse"), ("f-0002", "Tables parse well")] {
        seed(&setting, Node::new(id, Kind::Finding, title), "c")?;
    }
    assert_eq!(
        tick(&setting, NOW, NOW, &limits(2, 10), &mut Counted::default())?,
        Tick::Still(0)
    );
    Ok(())
}

#[test]
fn an_unchanged_project_is_counted_once_however_many_beats_pass_and_a_change_counts_it_afresh()
-> Result<(), Box<dyn Error>> {
    let setting = project("tick-counted")?;
    twins(&setting, 0..4)?;
    let mut counted = Counted::default();
    assert_eq!(tick(&setting, NOW, NOW, &limits(2, 10), &mut counted)?, Tick::Still(0));
    unlogged(&setting, 4..5)?;
    for beat in 1..4 {
        assert_eq!(
            tick(&setting, NOW + beat, NOW, &limits(2, 10), &mut counted)?,
            Tick::Still(0),
            "beat {beat} counted the graph again"
        );
    }
    assert_eq!(
        tick(&setting, NOW, NOW, &limits(2, 10), &mut Counted::default())?,
        start(&["a1"]),
        "a count from nothing sees the fifth set"
    );
    seed(&setting, Node::new("f-9z", Kind::Finding, "Cells escape"), "c")?;
    assert_eq!(tick(&setting, NOW, NOW, &limits(2, 10), &mut counted)?, start(&["a1"]));
    Ok(())
}

#[test]
fn a_kept_count_never_calls_a_tidy_run_again_that_ended_on_the_same_graph() -> Result<(), Box<dyn Error>> {
    let setting = project("tick-counted-ended")?;
    messy(&setting)?;
    let mut counted = Counted::default();
    assert_eq!(tick(&setting, NOW, NOW, &limits(2, 10), &mut counted)?, start(&["a1"]));
    let site = find(&setting.directory)?;
    write(&site, |ledger| {
        let mut job = Job::new("a1", "tidy", "", NOW);
        job.n = ledger.start_job(&job)?;
        job.ended_at = NOW + 1;
        ledger.end_job(&job).map(|_| ())
    })?;
    assert_eq!(
        tick(&setting, NOW + 2, NOW, &limits(2, 10), &mut counted)?,
        Tick::Still(0)
    );
    Ok(())
}

#[test]
fn a_task_of_goals_that_are_all_met_or_dropped_is_no_ready_task_but_one_of_an_open_goal_too_is()
-> Result<(), Box<dyn Error>> {
    let setting = project("tick-moot")?;
    for (id, status) in [
        ("g-0001", Status::Met),
        ("g-0002", Status::Dropped),
        ("g-0003", Status::Open),
    ] {
        let ended = Node {
            status,
            ..Node::new(id, Kind::Goal, "Cut the import time")
        };
        seed(&setting, ended, "human")?;
    }
    task(&setting, "t-0001")?;
    let site = find(&setting.directory)?;
    write(&site, |ledger| {
        ledger.insert_link(&Link::new("t-0001", Relation::PartOf, "g-0001"))?;
        ledger.insert_link(&Link::new("t-0001", Relation::PartOf, "g-0002"))
    })?;
    let mut counted = Counted::default();
    assert_eq!(
        tick(&setting, NOW, NOW, &limits(3, 10), &mut counted)?,
        start(&["a1"]),
        "only the open goal wants a planner"
    );
    task(&setting, "t-0002")?;
    task(&setting, "t-0003")?;
    write(&site, |ledger| {
        ledger.insert_link(&Link::new("t-0002", Relation::PartOf, "g-0001"))?;
        ledger.insert_link(&Link::new("t-0002", Relation::PartOf, "g-0003"))
    })?;
    assert_eq!(
        tick(&setting, NOW, NOW, &limits(3, 10), &mut counted)?,
        start(&["a1", "a2"]),
        "t-0002 and t-0003 are ready, t-0001 is not, and the open goal has its task"
    );
    Ok(())
}

#[test]
fn a_marked_node_calls_a_review_run_in_a_driven_project_as_long_as_the_policy_allows_one() -> Result<(), Box<dyn Error>>
{
    let setting = project("tick-marked")?;
    let flagged = Node {
        review: true,
        ..Node::new("f-0001", Kind::Finding, "Tables parse")
    };
    seed(&setting, flagged, "c")?;
    let mut counted = Counted::default();
    assert_eq!(
        tick(&setting, NOW, NOW, &limits(3, 10), &mut counted)?,
        Tick::Still(0),
        "nobody drives the project"
    );
    driven(&setting, NOW, 3, 10)?;
    assert_eq!(tick(&setting, NOW, NOW, &limits(3, 10), &mut counted)?, start(&["a1"]));
    let none = Limits {
        policy: USUAL.with(Key::Reviews, 0),
        ..limits(3, 10)
    };
    assert_eq!(tick(&setting, NOW, NOW, &none, &mut counted)?, Tick::Still(0));
    Ok(())
}
