use std::error::Error;

use hypha_app::{ADD, Arguments, Call, Order, Setting, perform, snapshot, work};
use hypha_domain::states::TaskState;

use super::leash::goal_with_task;
use super::{Act, driven, order, worker};
use crate::common::{NOW, project};

pub(super) fn on(task: &str) -> Order {
    Order {
        task: Some(task.to_owned()),
        ..order("a")
    }
}

fn start(setting: &Setting) -> Result<(), Box<dyn Error>> {
    driven(
        setting,
        Arguments::default()
            .with("command", "agent {brief}")
            .with("start", true),
    )?;
    Ok(())
}

fn stuck_task(setting: &Setting) -> Result<(), Box<dyn Error>> {
    goal_with_task(setting)?;
    for name in ["a", "b"] {
        let order = Order {
            task: Some("t-0001".to_owned()),
            ..self::order(name)
        };
        work(setting, &order, &worker(setting, Act::Leaves))?;
    }
    Ok(())
}

fn state(setting: &Setting) -> Result<Option<TaskState>, Box<dyn Error>> {
    Ok(snapshot(&setting.directory, NOW)?.states.get("t-0001").cloned())
}

fn needs(setting: &Setting) -> Result<Vec<String>, Box<dyn Error>> {
    let seen = snapshot(&setting.directory, NOW)?;
    Ok(seen
        .concerns
        .into_iter()
        .filter(|concern| concern.trouble.label() == "STUCK")
        .map(|concern| concern.subject)
        .collect())
}

#[test]
fn a_stuck_task_goes_to_the_planner_and_no_worker_gets_it() -> Result<(), Box<dyn Error>> {
    let setting = project("stuck-planner")?;
    start(&setting)?;
    stuck_task(&setting)?;
    assert_eq!(state(&setting)?, Some(TaskState::Stuck(2)));
    let hand = worker(&setting, Act::Plans);
    work(&setting, &order("c"), &hand)?;
    assert_eq!(hand.role.borrow().as_str(), "plan");
    let brief = hand.brief.borrow().clone();
    assert!(
        brief.contains("STUCK      t-0001 \"Parse tables\" · 2 runs without a result"),
        "{brief}"
    );
    Ok(())
}

#[test]
fn a_driven_project_shows_the_human_a_stuck_task_only_after_a_planning_round_left_it_as_it_was()
-> Result<(), Box<dyn Error>> {
    let setting = project("stuck-needs-you")?;
    start(&setting)?;
    stuck_task(&setting)?;
    assert_eq!(
        needs(&setting)?,
        Vec::<String>::new(),
        "no planning round has seen it yet"
    );
    work(&setting, &order("c"), &worker(&setting, Act::Plans))?;
    assert_eq!(state(&setting)?, Some(TaskState::Stuck(2)));
    let listed = needs(&setting)?;
    assert_eq!(listed.len(), 1, "{listed:?}");
    assert!(
        listed
            .iter()
            .all(|line| line.contains("t-0001") && line.contains("2 runs without a result")),
        "{listed:?}"
    );
    Ok(())
}

#[test]
fn a_project_nobody_drives_shows_the_human_a_stuck_task_at_once() -> Result<(), Box<dyn Error>> {
    let setting = project("stuck-undriven")?;
    stuck_task(&setting)?;
    assert_eq!(needs(&setting)?.len(), 1);
    Ok(())
}

#[test]
fn a_planning_round_that_split_the_stuck_task_frees_it_and_it_reaches_nobody() -> Result<(), Box<dyn Error>> {
    let setting = project("stuck-split")?;
    start(&setting)?;
    stuck_task(&setting)?;
    work(&setting, &order("c"), &worker(&setting, Act::Splits))?;
    assert_ne!(state(&setting)?, Some(TaskState::Stuck(2)));
    assert_eq!(needs(&setting)?, Vec::<String>::new());
    Ok(())
}

#[test]
fn a_blocker_linked_to_a_stuck_task_reshapes_it_and_it_is_stuck_no_longer() -> Result<(), Box<dyn Error>> {
    let setting = project("stuck-blocked")?;
    stuck_task(&setting)?;
    assert_eq!(needs(&setting)?.len(), 1);
    let blocker = Arguments::default()
        .with("kind", "task")
        .with("title", "Collect the samples first")
        .with("criterion", "the samples are in")
        .with("blocks", vec!["t-0001".to_owned()]);
    perform(&ADD, &Call::new(setting.clone(), NOW, 77, blocker))?;
    assert_eq!(needs(&setting)?, Vec::<String>::new());
    Ok(())
}
