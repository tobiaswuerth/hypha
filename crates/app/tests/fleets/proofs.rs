use std::error::Error;
use std::path::PathBuf;

use hypha_app::{ADD, Arguments, Call, Counted, NEXT, Setting, UPDATE, begin, cycle, perform, tick};
use hypha_domain::answers::Code;
use hypha_domain::planning::closed;
use hypha_domain::proofs::Proof;
use hypha_domain::render::proofs::{held_back, not_a_goal, only_human};
use hypha_domain::schedule::Tick;
use hypha_domain::statuses::Status;
use hypha_store::{find, read, write};

use super::{Fleet, driven, limits, start};
use crate::common::{NOW, named, project};

const PROOF_SECONDS: i64 = 60;

pub(super) fn checked_goal(setting: &Setting, check: &str) -> Result<String, Box<dyn Error>> {
    let arguments = Arguments::default()
        .with("kind", "goal")
        .with("title", "Tables load")
        .with("criterion", "every table loads")
        .with("check", check);
    let added = perform(&ADD, &Call::new(setting.clone(), NOW, 3, arguments))?;
    Ok(added.split_whitespace().nth(1).ok_or("no id")?.to_owned())
}

fn proof(setting: &Setting, goal: &str) -> Result<Option<Proof>, Box<dyn Error>> {
    let site = find(&setting.directory)?;
    Ok(read(&site, |ledger| ledger.proof(goal))?)
}

fn status(setting: &Setting, id: &str) -> Result<Status, Box<dyn Error>> {
    let site = find(&setting.directory)?;
    Ok(read(&site, |ledger| ledger.node(id))?.ok_or("no node")?.status)
}

pub(super) fn checking(exit: i32, says: &str) -> Fleet {
    Fleet {
        exit: Some(exit),
        says: says.to_owned(),
        ..Fleet::default()
    }
}

#[test]
fn a_check_is_started_on_one_beat_and_meets_its_goal_on_a_later_one_once_it_passed() -> Result<(), Box<dyn Error>> {
    let setting = project("proof-met")?;
    let goal = checked_goal(&setting, "cargo test")?;
    assert_eq!(proof(&setting, &goal)?, Some(Proof::new(&goal, "cargo test")));
    driven(&setting, NOW, 1, 10)?;
    let mut fleet = checking(0, "12 passed\n");
    let first = cycle(&setting, NOW + 1, "/bin/hypha", &mut fleet, &mut Counted::default())?.unwrap_or_default();
    assert!(!first.contains("the check of"), "{first}");
    assert_eq!(fleet.proved, [("cargo test".to_owned(), setting.directory.clone())]);
    assert_eq!(fleet.limit, 120);
    let begun = proof(&setting, &goal)?.ok_or("no proof")?;
    assert_eq!((begun.at, begun.passed, begun.said.as_str()), (NOW + 1, false, ""));
    let notice =
        cycle(&setting, NOW + 2, "/bin/hypha", &mut fleet, &mut Counted::default())?.ok_or("nothing was said")?;
    assert!(
        notice.starts_with(&format!("the check of {goal} passed, so it is met")),
        "{notice}"
    );
    assert_eq!(status(&setting, &goal)?, Status::Met);
    let kept = proof(&setting, &goal)?.ok_or("no proof")?;
    assert_eq!(
        (kept.passed, kept.at, kept.said.as_str()),
        (true, NOW + 1, "exit 0: 12 passed")
    );
    Ok(())
}

#[test]
fn a_failing_check_is_kept_shown_to_the_planner_and_run_again_after_a_change() -> Result<(), Box<dyn Error>> {
    let setting = project("proof-failed")?;
    let goal = checked_goal(&setting, "python -m unittest")?;
    driven(&setting, NOW, 1, 10)?;
    let mut fleet = checking(1, "budget warns on add ... FAILED\n");
    cycle(&setting, NOW + 1, "/bin/hypha", &mut fleet, &mut Counted::default())?;
    let notice =
        cycle(&setting, NOW + 2, "/bin/hypha", &mut fleet, &mut Counted::default())?.ok_or("nothing was said")?;
    assert!(
        notice.starts_with(&format!(
            "the check of {goal} failed: exit 1: budget warns on add ... FAILED"
        )),
        "{notice}"
    );
    assert_eq!(status(&setting, &goal)?, Status::Open);
    cycle(
        &setting,
        NOW + 2 + PROOF_SECONDS,
        "/bin/hypha",
        &mut fleet,
        &mut Counted::default(),
    )?;
    assert_eq!(fleet.proved.len(), 1);
    let planned = perform(
        &NEXT,
        &Call {
            arguments: Arguments::default().with("claim", true),
            ..named(&setting, "p", NOW + 3)
        },
    )?;
    assert!(
        planned.contains("check `python -m unittest` failed just now: exit 1: budget warns on add ... FAILED"),
        "{planned}"
    );
    let finding = Arguments::default()
        .with("kind", "finding")
        .with("title", "The budget warning needs the month")
        .with("refs", "tally/cli.py");
    perform(
        &ADD,
        &Call {
            arguments: finding,
            ..named(&setting, "b", NOW + 4)
        },
    )?;
    cycle(
        &setting,
        NOW + 4 + PROOF_SECONDS,
        "/bin/hypha",
        &mut fleet,
        &mut Counted::default(),
    )?;
    assert_eq!(fleet.proved.len(), 2);
    Ok(())
}

#[test]
fn a_check_whose_command_changed_while_it_ran_counts_for_nothing_and_runs_anew() -> Result<(), Box<dyn Error>> {
    let setting = project("proof-changed")?;
    let goal = checked_goal(&setting, "cargo test")?;
    driven(&setting, NOW, 1, 10)?;
    let changed = Arguments::default()
        .with("id", goal.as_str())
        .with("check", "cargo test --all");
    let mut fleet = Fleet {
        meanwhile: Some(Call::new(setting.clone(), NOW + 1, 3, changed)),
        ..checking(0, "")
    };
    cycle(&setting, NOW + 1, "/bin/hypha", &mut fleet, &mut Counted::default())?;
    let second = cycle(&setting, NOW + 2, "/bin/hypha", &mut fleet, &mut Counted::default())?.unwrap_or_default();
    assert!(!second.contains("the check of"), "{second}");
    assert_eq!(status(&setting, &goal)?, Status::Open);
    let third =
        cycle(&setting, NOW + 3, "/bin/hypha", &mut fleet, &mut Counted::default())?.ok_or("nothing was said")?;
    assert!(
        third.starts_with(&format!("the check of {goal} passed, so it is met")),
        "{third}"
    );
    let commands: Vec<&str> = fleet.proved.iter().map(|(command, _)| command.as_str()).collect();
    assert_eq!(commands, ["cargo test", "cargo test --all"]);
    Ok(())
}

#[test]
fn a_check_is_said_also_when_every_agent_is_busy() -> Result<(), Box<dyn Error>> {
    let setting = project("proof-busy")?;
    let goal = checked_goal(&setting, "cargo test")?;
    driven(&setting, NOW, 1, 10)?;
    begin(&setting, "a1", "agent", NOW)?;
    let mut fleet = checking(1, "2 failed\n");
    assert_eq!(
        cycle(&setting, NOW + 1, "/bin/hypha", &mut fleet, &mut Counted::default())?,
        None
    );
    let notice =
        cycle(&setting, NOW + 2, "/bin/hypha", &mut fleet, &mut Counted::default())?.ok_or("nothing was said")?;
    assert_eq!(notice, format!("the check of {goal} failed: exit 1: 2 failed"));
    assert_eq!(fleet.started, Vec::<(Vec<String>, PathBuf)>::new());
    Ok(())
}

#[test]
fn a_check_that_cannot_start_or_be_watched_fails_with_why() -> Result<(), Box<dyn Error>> {
    let setting = project("proof-unstarted")?;
    let goal = checked_goal(&setting, "nowhere --at-all")?;
    driven(&setting, NOW, 1, 10)?;
    let mut fleet = Fleet {
        unprovable: true,
        ..Fleet::default()
    };
    let notice =
        cycle(&setting, NOW + 1, "/bin/hypha", &mut fleet, &mut Counted::default())?.ok_or("nothing was said")?;
    assert!(
        notice.starts_with(&format!("the check of {goal} failed: did not start: no such program")),
        "{notice}"
    );
    let watched = project("proof-unwatched")?;
    let lost = checked_goal(&watched, "cargo test")?;
    driven(&watched, NOW, 1, 10)?;
    let mut blind = Fleet {
        unwatchable: true,
        ..Fleet::default()
    };
    cycle(&watched, NOW + 1, "/bin/hypha", &mut blind, &mut Counted::default())?;
    let told =
        cycle(&watched, NOW + 2, "/bin/hypha", &mut blind, &mut Counted::default())?.ok_or("nothing was said")?;
    assert!(
        told.starts_with(&format!(
            "the check of {lost} failed: could not be watched: the handle broke"
        )),
        "{told}"
    );
    Ok(())
}

#[test]
fn a_goal_settled_while_its_check_ran_stays_as_it_was_and_is_not_said_met() -> Result<(), Box<dyn Error>> {
    let setting = project("proof-dropped")?;
    let goal = checked_goal(&setting, "cargo test")?;
    driven(&setting, NOW, 1, 10)?;
    let mut fleet = checking(0, "");
    cycle(&setting, NOW + 1, "/bin/hypha", &mut fleet, &mut Counted::default())?;
    let dropped = Arguments::default().with("id", goal.as_str()).with("status", "dropped");
    perform(&UPDATE, &Call::new(setting.clone(), NOW + 2, 3, dropped))?;
    let notice = cycle(&setting, NOW + 3, "/bin/hypha", &mut fleet, &mut Counted::default())?.unwrap_or_default();
    assert!(!notice.contains("the check of"), "{notice}");
    assert_eq!(status(&setting, &goal)?, Status::Dropped);
    assert!(proof(&setting, &goal)?.is_some_and(|kept| kept.passed));
    Ok(())
}

#[test]
fn a_check_that_failed_after_the_last_planning_round_makes_planning_due() -> Result<(), Box<dyn Error>> {
    let setting = project("proof-news")?;
    let goal = checked_goal(&setting, "cargo test")?;
    let site = find(&setting.directory)?;
    let newest = read(&site, |ledger| ledger.newest())?;
    write(&site, |ledger| {
        ledger.take_lease(&closed("p", NOW + 1, newest, &[]), NOW + 1)
    })?;
    assert_eq!(
        tick(&setting, NOW + 2, NOW, &limits(1, 10), &mut Counted::default())?,
        Tick::Still(1)
    );
    write(&site, |ledger| {
        ledger.begin_proof(&goal, "cargo test", 0, NOW + 3)?;
        ledger.end_proof(&goal, "cargo test", false, "exit 1: 2 failed")
    })?;
    assert_eq!(
        tick(&setting, NOW + 4, NOW, &limits(1, 10), &mut Counted::default())?,
        start(&["a1"])
    );
    Ok(())
}

#[test]
fn a_check_that_still_runs_is_not_started_again() -> Result<(), Box<dyn Error>> {
    let setting = project("proof-running")?;
    let goal = checked_goal(&setting, "cargo test")?;
    driven(&setting, NOW, 1, 10)?;
    let mut fleet = Fleet {
        running: vec![goal],
        ..checking(0, "")
    };
    cycle(&setting, NOW + 1, "/bin/hypha", &mut fleet, &mut Counted::default())?;
    assert_eq!(fleet.proved, Vec::<(String, PathBuf)>::new());
    Ok(())
}

#[test]
fn only_the_human_sets_a_check_and_only_on_a_goal() -> Result<(), Box<dyn Error>> {
    let setting = project("proof-human")?;
    let whole = Arguments::default()
        .with("kind", "goal")
        .with("title", "Ship the importer")
        .with("criterion", "the importer is released");
    let whole = perform(&ADD, &Call::new(setting.clone(), NOW, 5, whole))?;
    let whole = whole.split_whitespace().nth(1).ok_or("no id")?.to_owned();
    let asked = Arguments::default()
        .with("kind", "goal")
        .with("parent", whole.as_str())
        .with("title", "Tables load")
        .with("criterion", "every table loads")
        .with("check", "cargo test");
    let refused = perform(
        &ADD,
        &Call {
            arguments: asked,
            ..named(&setting, "a", NOW)
        },
    )
    .err()
    .ok_or("an agent set a check")?;
    assert_eq!(refused.code, Code::Refused);
    assert!(refused.message.starts_with(&only_human()), "{}", refused.message);
    let task = Arguments::default()
        .with("kind", "task")
        .with("title", "Parse tables")
        .with("criterion", "tables parse")
        .with("check", "cargo test");
    let wrong = perform(&ADD, &Call::new(setting.clone(), NOW, 3, task))
        .err()
        .ok_or("a task took a check")?;
    assert_eq!((wrong.code, wrong.message), (Code::Argument, not_a_goal("task")));
    let goal = checked_goal(&setting, "cargo test")?;
    let changed = Arguments::default()
        .with("id", goal.as_str())
        .with("check", "cargo test --all");
    let answer = perform(&UPDATE, &Call::new(setting.clone(), NOW + 1, 3, changed))?;
    assert!(answer.contains("check set: `cargo test --all`"), "{answer}");
    assert_eq!(proof(&setting, &goal)?, Some(Proof::new(&goal, "cargo test --all")));
    let theirs = Arguments::default().with("id", goal.as_str()).with("check", "true");
    let barred = perform(
        &UPDATE,
        &Call {
            arguments: theirs,
            ..named(&setting, "a", NOW + 2)
        },
    )
    .err()
    .ok_or("an agent changed a check")?;
    assert_eq!(barred.code, Code::Refused);
    Ok(())
}

#[test]
fn an_agent_may_not_mark_a_checked_goal_met_and_the_human_may() -> Result<(), Box<dyn Error>> {
    let setting = project("proof-guarded")?;
    let goal = checked_goal(&setting, "cargo test")?;
    let met = Arguments::default().with("id", goal.as_str()).with("status", "met");
    let refused = perform(
        &UPDATE,
        &Call {
            arguments: met.clone(),
            ..named(&setting, "r", NOW + 1)
        },
    )
    .err()
    .ok_or("an agent marked a checked goal met")?;
    assert_eq!(refused.code, Code::Refused);
    assert!(
        refused.message.starts_with(&held_back(&goal, "cargo test")),
        "{}",
        refused.message
    );
    perform(&UPDATE, &Call::new(setting.clone(), NOW + 2, 3, met))?;
    assert_eq!(status(&setting, &goal)?, Status::Met);
    Ok(())
}
