use std::error::Error;

use hypha_app::{Arguments, Call, Order, UPDATE, perform, snapshot, work};
use hypha_domain::kinds::Kind;
use hypha_domain::relations::Relation;
use hypha_domain::values::{Link, Node};
use hypha_store::{find, write};

use super::{Act, driven, order, tables, task, worker};
use crate::common::{NOW, project, seed};

pub(super) fn on(task: &str) -> Order {
    Order {
        task: Some(task.to_owned()),
        ..order("a")
    }
}

fn stuck(setting: &hypha_app::Setting, task: &str) -> Result<String, Box<dyn Error>> {
    work(setting, &on(task), &worker(setting, Act::Leaves))?;
    Ok(work(setting, &on(task), &worker(setting, Act::Leaves))?)
}

fn twice(setting: &hypha_app::Setting) -> Result<String, Box<dyn Error>> {
    stuck(setting, "t-0001")
}

pub(super) fn below(setting: &hypha_app::Setting, id: &str, goal: &str) -> Result<(), Box<dyn Error>> {
    seed(setting, Node::new(id, Kind::Task, "Check in the samples"), "human")?;
    let site = find(&setting.directory)?;
    write(&site, |ledger| {
        ledger.insert_link(&Link::new(id, Relation::PartOf, goal))
    })?;
    Ok(())
}

pub(super) fn obstacles(setting: &hypha_app::Setting) -> Result<Vec<Node>, Box<dyn Error>> {
    let seen = snapshot(&setting.directory, NOW)?;
    let blocking: Vec<&str> = seen
        .links
        .iter()
        .filter(|link| link.relation == Relation::Blocks && link.target == "t-0001")
        .map(|link| link.source.as_str())
        .collect();
    Ok(seen
        .nodes
        .into_iter()
        .filter(|node| node.kind == Kind::Goal && blocking.contains(&node.id.as_str()))
        .collect())
}

pub(super) fn met(setting: &hypha_app::Setting, goal: &str) -> Result<(), Box<dyn Error>> {
    let arguments = Arguments::default().with("id", goal).with("status", "met");
    perform(&UPDATE, &Call::new(setting.clone(), NOW, 4, arguments))?;
    Ok(())
}

#[test]
fn a_driven_project_clears_the_way_for_a_stuck_task_twice_before_it_asks_the_human() -> Result<(), Box<dyn Error>> {
    let setting = project("job-obstacle")?;
    tables(&setting)?;
    driven(
        &setting,
        Arguments::default()
            .with("command", "agent {brief}")
            .with("start", true),
    )?;
    let said = twice(&setting)?;
    let first = obstacles(&setting)?;
    let [goal] = first.as_slice() else {
        return Err(format!("not one goal clears the way: {first:?}").into());
    };
    assert_eq!(goal.title, "Clear the way for t-0001: Parse tables");
    assert_eq!(
        goal.criterion,
        "t-0001 can go on: what kept its last runs from a result is resolved or worked around"
    );
    assert!(
        goal.body.starts_with(
            "No run finished t-0001. What the last runs left:\n- a: the run ended before it concluded: a ended with \
             exit code 1\n"
        ),
        "{}",
        goal.body
    );
    let waits = format!(
        "t-0001 waits on {} \"Clear the way for t-0001: Parse tables\" now: a planner plans it, and t-0001 is ready \
         again once it is met",
        goal.id
    );
    assert!(said.contains(&waits), "{said}");
    assert!(!said.contains("asks you"), "{said}");
    met(&setting, &goal.id)?;
    twice(&setting)?;
    let second = obstacles(&setting)?;
    let fresh = second
        .iter()
        .find(|node| node.id != goal.id)
        .ok_or("the second time got no goal of its own")?;
    met(&setting, &fresh.id)?;
    let asked = twice(&setting)?;
    assert!(asked.contains("which asks you what should change"), "{asked}");
    assert_eq!(obstacles(&setting)?.len(), 2);
    let question = asked
        .split_once("t-0001 now waits on ")
        .and_then(|(_, rest)| rest.split_once(','))
        .map(|(id, _)| id.to_owned())
        .ok_or("no question named")?;
    assert_eq!(task(&setting, &question)?.recipient, "human");
    Ok(())
}

#[test]
fn a_stuck_task_two_goals_deep_in_clearing_the_way_asks_the_human() -> Result<(), Box<dyn Error>> {
    let setting = project("job-obstacle-deep")?;
    tables(&setting)?;
    driven(
        &setting,
        Arguments::default()
            .with("command", "agent {brief}")
            .with("start", true),
    )?;
    twice(&setting)?;
    let first = obstacles(&setting)?;
    let outer = first.first().ok_or("no goal clears the way for t-0001")?;
    below(&setting, "t-0002", &outer.id)?;
    let said = stuck(&setting, "t-0002")?;
    assert!(said.contains("t-0002 waits on "), "{said}");
    assert!(!said.contains("asks you"), "{said}");
    let seen = snapshot(&setting.directory, NOW)?;
    let inner = seen
        .links
        .iter()
        .find(|link| link.relation == Relation::Blocks && link.target == "t-0002")
        .map(|link| link.source.clone())
        .ok_or("no goal clears the way for t-0002")?;
    assert!(
        seen.links
            .iter()
            .any(|link| link.source == inner && link.relation == Relation::PartOf && link.target == outer.id),
        "the inner goal is not part of the outer one"
    );
    below(&setting, "t-0003", &inner)?;
    let asked = stuck(&setting, "t-0003")?;
    assert!(asked.contains("t-0003 now waits on "), "{asked}");
    assert!(asked.contains("which asks you what should change"), "{asked}");
    Ok(())
}
