mod acts;
mod common;

use std::error::Error;

use acts::{act, added, stored};
use common::{NOW, claim, named, project, seed};
use hypha_app::{ADD, Arguments, CONCLUDE, NEXT, Setting};
use hypha_domain::kinds::Kind;
use hypha_domain::planning::PLAN;
use hypha_domain::relations::Relation;
use hypha_domain::statuses::Status;
use hypha_domain::values::{Link, Node};
use hypha_store::{find, read, write};

fn measured(id: &str, kind: Kind, title: &str) -> Node {
    Node {
        criterion: format!("{title} is checked"),
        ..Node::new(id, kind, title)
    }
}

fn part_of(setting: &Setting, part: &str, whole: &str) -> Result<(), Box<dyn Error>> {
    let site = find(&setting.directory)?;
    write(&site, |ledger| {
        ledger.insert_link(&Link::new(part, Relation::PartOf, whole))
    })?;
    Ok(())
}

fn goal_with_task(setting: &Setting) -> Result<(), Box<dyn Error>> {
    seed(setting, measured("g-0001", Kind::Goal, "Tables load"), "human")?;
    seed(setting, measured("t-0001", Kind::Task, "Parse tables"), "human")?;
    part_of(setting, "t-0001", "g-0001")
}

fn on(id: &str) -> Arguments {
    Arguments::default().with("task", id)
}

fn finding(title: &str) -> Arguments {
    Arguments::default()
        .with("finding", vec![title.to_owned()])
        .with("refs", vec!["src/a.rs#L1".to_owned()])
}

#[test]
fn a_task_waits_on_its_open_parts_and_is_ready_again_once_they_settle() -> Result<(), Box<dyn Error>> {
    let setting = project("parts")?;
    goal_with_task(&setting)?;
    seed(&setting, measured("t-0002", Kind::Task, "Parse spans"), "human")?;
    part_of(&setting, "t-0002", "t-0001")?;
    let call = named(&setting, "a", NOW);
    let listed = act(&NEXT, &call, Arguments::default())?;
    assert!(listed.starts_with("ready: 1 task, best first\nt-0002 "), "{listed}");
    let refused = act(&NEXT, &call, on("t-0001")).err();
    let first = refused.map(|failure| failure.message.lines().next().unwrap_or_default().to_owned());
    assert_eq!(
        first,
        Some(
            "t-0001 waits on t-0002 open \"Parse spans\": settle those first, or take a ready task with hypha next \
             --claim"
                .to_owned()
        )
    );
    claim(&setting, "t-0002", "a", 0, NOW + 3_600)?;
    let concluded = act(&CONCLUDE, &call, finding("Spans parse"))?;
    assert!(
        concluded.contains("\nready now  t-0001 task open \"Parse tables\"\n"),
        "{concluded}"
    );
    let again = act(&NEXT, &call, Arguments::default())?;
    assert!(again.starts_with("ready: 1 task, best first\nt-0001 "), "{again}");
    Ok(())
}

#[test]
fn a_split_task_is_handed_back_without_a_checkpoint_and_not_concluded_while_parts_are_open()
-> Result<(), Box<dyn Error>> {
    let setting = project("split")?;
    goal_with_task(&setting)?;
    let call = named(&setting, "a", NOW);
    act(&NEXT, &call, on("t-0001"))?;
    let under = Arguments::default()
        .with("parent", "t-0001")
        .with("criterion", "merged spans parse");
    let answer = act(
        &ADD,
        &call,
        under.with("kind", "task").with("title", "Parse merged spans"),
    )?;
    assert!(
        answer.contains(
            "\nt-0001 waits on its parts now: hypha conclude --release hands it back, then hypha next --claim takes a \
             part\n"
        ),
        "{answer}"
    );
    let early = act(&CONCLUDE, &call, finding("Tables parse")).err();
    assert!(
        early.is_some_and(|failure| failure.message.starts_with("t-0001 has open parts t-")),
        "concluded while a part was open"
    );
    let released = act(&CONCLUDE, &call, Arguments::default().with("release", true))?;
    assert!(released.starts_with("released t-0001 "), "{released}");
    assert_eq!(stored(&setting, "t-0001")?.status, Status::Open);
    Ok(())
}

#[test]
fn next_plans_a_goal_without_an_open_task_before_taking_ready_work() -> Result<(), Box<dyn Error>> {
    let setting = project("unplanned")?;
    goal_with_task(&setting)?;
    seed(
        &setting,
        measured("g-0002", Kind::Goal, "Docs explain the import"),
        "human",
    )?;
    let claim = Arguments::default().with("claim", true);
    let planned = act(&NEXT, &named(&setting, "a", NOW), claim.clone())?;
    assert!(
        planned.starts_with("a goal has no open task yet: you plan it first, the planning lease is yours"),
        "{planned}"
    );
    let site = find(&setting.directory)?;
    let lease = read(&site, |ledger| ledger.lease(PLAN))?.ok_or("no planning lease")?;
    assert_eq!(lease.owner, "a");
    let worked = act(&NEXT, &named(&setting, "b", NOW), claim.clone())?;
    assert!(worked.starts_with("claimed t-0001 "), "{worked}");
    let scoped = act(&NEXT, &named(&setting, "c", NOW), claim.with("area", "elsewhere"))?;
    assert!(!scoped.starts_with("a goal has no open task"), "{scoped}");
    let part = added(
        &named(&setting, "a", NOW),
        "task",
        "Write the import docs",
        Arguments::default()
            .with("parent", "g-0002")
            .with("criterion", "the README explains the import"),
    )?;
    assert_eq!(stored(&setting, &part)?.status, Status::Open);
    Ok(())
}
