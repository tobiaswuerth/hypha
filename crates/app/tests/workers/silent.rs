use std::error::Error;

use hypha_app::{Counted, tick, work};
use hypha_domain::kinds::Kind;
use hypha_domain::policy::USUAL;
use hypha_domain::schedule::{Limits, Tick};
use hypha_domain::values::Node;
use hypha_store::{find, read};

use super::{Act, kept, lease, order, tables, worker};
use crate::common::{NOW, project, seed};

const LIMITS: Limits = Limits {
    workers: 1,
    runs: 10,
    policy: USUAL,
};

#[test]
fn a_run_that_never_calls_hypha_hands_its_task_back_as_it_was_for_the_next_worker() -> Result<(), Box<dyn Error>> {
    let setting = project("silent-task")?;
    tables(&setting)?;
    assert_eq!(
        work(&setting, &order("a"), &worker(&setting, Act::Mute))?,
        "a ended with exit code 0\na never called Hypha, so the run does not count against t-0001: its trace says \
         why\n"
    );
    let site = find(&setting.directory)?;
    assert_eq!(read(&site, |ledger| ledger.agent("a"))?, None);
    assert_eq!(
        work(&setting, &order("b"), &worker(&setting, Act::Concludes))?,
        "b ended with exit code 0\nb concluded t-0001\n"
    );
    let results: Vec<String> = kept(&setting, "t-0001")?
        .into_iter()
        .map(|[_, _, _, result]| result)
        .collect();
    assert_eq!(results, ["silent", "concluded"]);
    Ok(())
}

#[test]
fn a_planning_run_that_never_calls_hypha_leaves_the_planning_to_the_next_run() -> Result<(), Box<dyn Error>> {
    let setting = project("silent-plan")?;
    seed(
        &setting,
        Node::new("g-0001", Kind::Goal, "Cut the import time"),
        "human",
    )?;
    assert_eq!(
        work(&setting, &order("a"), &worker(&setting, Act::Mute))?,
        "a ended with exit code 0\na never called Hypha, so nothing was planned, reviewed, tidied or decided: its \
         trace says why\n"
    );
    assert_eq!(lease(&setting)?, None);
    assert_eq!(
        tick(&setting, NOW + 1, NOW, &LIMITS, &mut Counted::default())?,
        Tick::Start(vec!["a2".to_owned()])
    );
    Ok(())
}

#[test]
fn three_runs_in_a_row_that_never_call_hypha_stop_the_scheduler_until_the_next_start() -> Result<(), Box<dyn Error>> {
    let setting = project("silent-stop")?;
    seed(
        &setting,
        Node::new("g-0001", Kind::Goal, "Cut the import time"),
        "human",
    )?;
    for name in ["a1", "a2"] {
        work(&setting, &order(name), &worker(&setting, Act::Mute))?;
    }
    assert_eq!(
        tick(&setting, NOW + 1, NOW, &LIMITS, &mut Counted::default())?,
        Tick::Start(vec!["a3".to_owned()])
    );
    work(&setting, &order("a3"), &worker(&setting, Act::Mute))?;
    assert_eq!(
        tick(&setting, NOW + 1, NOW, &LIMITS, &mut Counted::default())?,
        Tick::Silenced
    );
    assert_eq!(
        tick(&setting, NOW + 1, NOW + 1, &LIMITS, &mut Counted::default())?,
        Tick::Start(vec!["a4".to_owned()])
    );
    Ok(())
}

#[test]
fn a_name_that_runs_again_right_after_a_silent_run_is_judged_by_its_own_calls() -> Result<(), Box<dyn Error>> {
    let setting = project("silent-again")?;
    tables(&setting)?;
    for _ in 0..2 {
        work(&setting, &order("a"), &worker(&setting, Act::Mute))?;
    }
    let results: Vec<String> = kept(&setting, "t-0001")?
        .into_iter()
        .map(|[_, _, _, result]| result)
        .collect();
    assert_eq!(results, ["silent", "silent"]);
    Ok(())
}
