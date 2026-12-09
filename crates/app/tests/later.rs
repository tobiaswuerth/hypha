mod acts;
mod common;

use std::error::Error;

use acts::{act, added, stored};
use common::{NOW, claim, named, project, seed};
use hypha_app::{Arguments, Counted, NEXT, Setting, UPDATE, begin, finish, snapshot, tick};
use hypha_domain::kinds::Kind;
use hypha_domain::policy::USUAL;
use hypha_domain::relations::Relation;
use hypha_domain::schedule::{Limits, Tick};
use hypha_domain::statuses::Status;
use hypha_domain::values::{Link, Node};
use hypha_store::{find, write};

fn move_to(setting: &Setting, id: &str, status: &str) -> Result<(), Box<dyn Error>> {
    let call = named(setting, "human", NOW + 1);
    act(
        &UPDATE,
        &call,
        Arguments::default().with("id", id).with("status", status),
    )?;
    Ok(())
}

fn ready(setting: &Setting) -> Result<Vec<String>, Box<dyn Error>> {
    Ok(snapshot(&setting.directory, NOW)?.ready)
}

fn goal_with_task(name: &str) -> Result<(Setting, String), Box<dyn Error>> {
    let setting = project(name)?;
    let human = named(&setting, "human", NOW);
    let criterion = Arguments::default().with("criterion", "all tables load");
    let goal = added(&human, "goal", "Tables load", criterion)?;
    seed(&setting, Node::new("t-0001", Kind::Task, "Parse tables"), "human")?;
    let site = find(&setting.directory)?;
    write(&site, |ledger| {
        ledger.insert_link(&Link::new("t-0001", Relation::PartOf, &goal))
    })?;
    Ok((setting, goal))
}

#[test]
fn a_task_parked_as_later_is_not_ready_or_claimed_until_it_is_opened_again() -> Result<(), Box<dyn Error>> {
    let setting = project("later-task")?;
    seed(&setting, Node::new("t-0001", Kind::Task, "Parse tables"), "human")?;
    assert_eq!(ready(&setting)?, ["t-0001"]);
    move_to(&setting, "t-0001", "later")?;
    assert_eq!(stored(&setting, "t-0001")?.status, Status::Later);
    assert_eq!(ready(&setting)?, Vec::<String>::new());
    let agent = named(&setting, "a", NOW + 2);
    let listed = act(&NEXT, &agent, Arguments::default())?;
    assert!(
        listed.starts_with("nothing ready: no goal is open; take a later one up"),
        "{listed}"
    );
    assert!(
        listed.contains("LATER      t-0001 \"Parse tables\" · hypha update t-0001 --status open\n"),
        "{listed}"
    );
    let refused = act(&NEXT, &agent, Arguments::default().with("task", "t-0001"))
        .err()
        .ok_or("a later task was claimed")?;
    assert!(
        refused
            .message
            .starts_with("t-0001 is later: hypha update t-0001 --status open takes it up again"),
        "{}",
        refused.message
    );
    move_to(&setting, "t-0001", "open")?;
    assert_eq!(ready(&setting)?, ["t-0001"]);
    Ok(())
}

#[test]
fn parking_a_claimed_task_frees_its_claim() -> Result<(), Box<dyn Error>> {
    let setting = project("later-claimed")?;
    seed(&setting, Node::new("t-0001", Kind::Task, "Parse tables"), "human")?;
    claim(&setting, "t-0001", "b", 0, NOW + 900)?;
    move_to(&setting, "t-0001", "later")?;
    let parked = stored(&setting, "t-0001")?;
    assert_eq!((parked.status, parked.claim), (Status::Later, None));
    Ok(())
}

#[test]
fn the_tasks_of_a_later_goal_are_not_ready_until_the_goal_is_open_again() -> Result<(), Box<dyn Error>> {
    let (setting, goal) = goal_with_task("later-goal")?;
    assert_eq!(ready(&setting)?, ["t-0001"]);
    move_to(&setting, &goal, "later")?;
    assert_eq!(stored(&setting, &goal)?.status, Status::Later);
    assert_eq!(ready(&setting)?, Vec::<String>::new());
    move_to(&setting, &goal, "open")?;
    assert_eq!(ready(&setting)?, ["t-0001"]);
    Ok(())
}

#[test]
fn a_part_that_is_later_holds_its_whole_back() -> Result<(), Box<dyn Error>> {
    let setting = project("later-part")?;
    seed(&setting, Node::new("t-0001", Kind::Task, "Parse tables"), "human")?;
    seed(&setting, Node::new("t-0002", Kind::Task, "Parse the header"), "human")?;
    let site = find(&setting.directory)?;
    write(&site, |ledger| {
        ledger.insert_link(&Link::new("t-0002", Relation::PartOf, "t-0001"))
    })?;
    assert_eq!(ready(&setting)?, ["t-0002"]);
    move_to(&setting, "t-0002", "later")?;
    assert_eq!(ready(&setting)?, Vec::<String>::new());
    let waiting = snapshot(&setting.directory, NOW)?.blocked;
    let held: Vec<(&str, Vec<&str>)> = waiting
        .iter()
        .map(|each| {
            (
                each.task.id.as_str(),
                each.blockers.iter().map(|node| node.id.as_str()).collect(),
            )
        })
        .collect();
    assert_eq!(held, [("t-0001", vec!["t-0002"])]);
    Ok(())
}

#[test]
fn a_planner_is_told_what_waits_as_later_and_how_to_take_it_up() -> Result<(), Box<dyn Error>> {
    let (setting, goal) = goal_with_task("later-agenda")?;
    let human = named(&setting, "human", NOW);
    let other = added(
        &human,
        "goal",
        "Tables export",
        Arguments::default().with("criterion", "all tables export"),
    )?;
    move_to(&setting, "t-0001", "later")?;
    move_to(&setting, &other, "later")?;
    let planning = Arguments::default().with("claim", true);
    let answer = act(&NEXT, &named(&setting, "a", NOW + 2), planning)?;
    let expected = [
        format!("GOALS      {goal} \"Tables load\" · when: all tables load · 0 of 1 tasks settled\n"),
        format!("LATER      t-0001 \"Parse tables\" · serves {goal} · hypha update t-0001 --status open\n"),
        format!("           {other} \"Tables export\" · hypha update {other} --status open\n"),
    ];
    for part in expected {
        assert!(answer.contains(&part), "{part} in {answer}");
    }
    Ok(())
}

#[test]
fn with_only_later_items_left_the_scheduler_starts_a_planner_and_no_worker() -> Result<(), Box<dyn Error>> {
    let (setting, goal) = goal_with_task("later-tick")?;
    let limits = Limits {
        workers: 3,
        runs: 10,
        policy: USUAL,
    };
    let started = |setting: &Setting| tick(setting, NOW, NOW, &limits, &mut Counted::default());
    begin(&setting, "b", "agent", NOW)?;
    move_to(&setting, "t-0001", "later")?;
    assert_eq!(started(&setting)?, Tick::Start(vec!["a1".to_owned()]));
    finish(&setting, "b")?;
    move_to(&setting, &goal, "later")?;
    assert_eq!(started(&setting)?, Tick::Still(0));
    Ok(())
}

#[test]
fn a_planner_with_no_open_goal_but_a_later_one_is_told_to_take_it_up() -> Result<(), Box<dyn Error>> {
    let (setting, goal) = goal_with_task("later-only")?;
    move_to(&setting, &goal, "later")?;
    let planning = Arguments::default().with("claim", true);
    let answer = act(&NEXT, &named(&setting, "a", NOW + 2), planning)?;
    let expected = format!(
        "nothing ready: no goal is open; take a later one up with hypha update <id> --status open, or only the human \
         sets goals: ask for one with hypha add question \"<what you need>\" --to human, or end here\n\
         LATER      {goal} \"Tables load\" · hypha update {goal} --status open\n"
    );
    assert!(answer.starts_with(&expected), "{answer}");
    Ok(())
}
