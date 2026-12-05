mod acts;
mod common;

use std::error::Error;

use acts::{act, added, stored};
use common::{NOW, claim, named, project, seed};
use hypha_app::{Arguments, CONCLUDE, NEXT, Setting, UPDATE, snapshot};
use hypha_domain::answers::Code;
use hypha_domain::kinds::Kind;
use hypha_domain::relations::Relation;
use hypha_domain::statuses::Status;
use hypha_domain::values::{Link, Node};
use hypha_store::{find, write};

const MUST: &str = "The sample tables are checked in";

fn planned(name: &str) -> Result<(Setting, String), Box<dyn Error>> {
    let setting = project(name)?;
    let human = named(&setting, "human", NOW);
    let target = added(
        &human,
        "goal",
        "Tables load",
        Arguments::default().with("criterion", "every sample table loads"),
    )?;
    let task = Node {
        area: "ingest".to_owned(),
        priority: 1,
        ..Node::new("t-0001", Kind::Task, "Parse tables")
    };
    seed(&setting, task, "human")?;
    let site = find(&setting.directory)?;
    write(&site, |ledger| {
        ledger.insert_link(&Link::new("t-0001", Relation::PartOf, &target))
    })?;
    Ok((setting, target))
}

fn handed(blocked: &str) -> Arguments {
    Arguments::default()
        .with("release", true)
        .with("remaining", "parse the merged cells")
        .with("blocked", blocked)
}

#[test]
fn a_task_handed_back_as_blocked_waits_on_a_goal_for_what_must_hold_first() -> Result<(), Box<dyn Error>> {
    let (setting, target) = planned("blocked-goal")?;
    let call = named(&setting, "a", NOW);
    act(&NEXT, &call, Arguments::default().with("task", "t-0001"))?;
    let answer = act(&CONCLUDE, &call, handed(MUST))?;
    let seen = snapshot(&setting.directory, NOW)?;
    let goal = seen
        .nodes
        .iter()
        .find(|node| node.kind == Kind::Goal && node.title == MUST)
        .ok_or("no goal for what blocks the task")?;
    assert_eq!(
        (
            goal.criterion.as_str(),
            goal.area.as_str(),
            goal.priority,
            goal.author.as_str()
        ),
        (MUST, "ingest", 1, "a")
    );
    assert_eq!(
        goal.body,
        "Clears the way for t-0001 \"Parse tables\", which waits on it."
    );
    let mut links: Vec<(Relation, &str)> = seen
        .links
        .iter()
        .filter(|link| link.source == goal.id)
        .map(|link| (link.relation, link.target.as_str()))
        .collect();
    links.sort_unstable();
    let mut wanted = [
        (Relation::Blocks, "t-0001"),
        (Relation::DerivedFrom, "t-0001"),
        (Relation::PartOf, target.as_str()),
    ];
    wanted.sort_unstable();
    assert_eq!(links, wanted);
    let waits = format!(
        "t-0001 waits on {} \"{MUST}\" now: a planner plans it, and t-0001 is ready again once it is met",
        goal.id
    );
    assert!(answer.contains(&waits), "{answer}");
    assert_eq!(stored(&setting, "t-0001")?.status, Status::Open);
    let other = named(&setting, "b", NOW + 1);
    let refused = act(&NEXT, &other, Arguments::default().with("task", "t-0001"))
        .err()
        .ok_or("a blocked task was claimed")?;
    assert!(refused.message.starts_with("t-0001 waits on "), "{}", refused.message);
    let met = Arguments::default().with("id", goal.id.as_str()).with("status", "met");
    act(&UPDATE, &named(&setting, "human", NOW + 2), met)?;
    act(&NEXT, &other, Arguments::default().with("task", "t-0001"))?;
    assert_eq!(stored(&setting, "t-0001")?.status, Status::Claimed);
    Ok(())
}

#[test]
fn only_a_hand_back_names_what_blocks_it_in_one_line() -> Result<(), Box<dyn Error>> {
    let (setting, _) = planned("blocked-refused")?;
    claim(&setting, "t-0001", "a", 0, NOW + 900)?;
    let call = named(&setting, "a", NOW);
    let finished = Arguments::default()
        .with("finding", "Tables parse")
        .with("refs", "src/a.rs")
        .with("blocked", MUST);
    let refused = act(&CONCLUDE, &call, finished)
        .err()
        .ok_or("a finished task named a blocker")?;
    assert_eq!(
        (refused.code, refused.message.lines().next().unwrap_or_default()),
        (
            Code::Argument,
            "--blocked hands the task back: add --release, or leave --blocked out when the task is finished"
        )
    );
    let long = "x".repeat(121);
    let refused = act(&CONCLUDE, &call, handed(&long))
        .err()
        .ok_or("a blocker past a title was taken")?;
    assert_eq!(
        (refused.code, refused.message.lines().next().unwrap_or_default()),
        (
            Code::Argument,
            "--blocked is one line of 1 to 120 characters that says what must hold before the task can go on: \
             shorten it, and put the rest in --remaining"
        )
    );
    assert_eq!(stored(&setting, "t-0001")?.status, Status::Claimed);
    Ok(())
}

#[test]
fn a_part_handed_back_as_blocked_puts_its_goal_under_the_goals_above_it_once() -> Result<(), Box<dyn Error>> {
    let (setting, target) = planned("blocked-part")?;
    seed(&setting, Node::new("t-0002", Kind::Task, "Parse the header"), "human")?;
    let site = find(&setting.directory)?;
    write(&site, |ledger| {
        ledger.insert_link(&Link::new("t-0002", Relation::PartOf, "t-0001"))?;
        ledger.insert_link(&Link::new("t-0002", Relation::PartOf, &target))
    })?;
    claim(&setting, "t-0002", "a", 0, NOW + 900)?;
    act(&CONCLUDE, &named(&setting, "a", NOW), handed(MUST))?;
    let seen = snapshot(&setting.directory, NOW)?;
    let goal = seen
        .nodes
        .iter()
        .find(|node| node.title == MUST)
        .ok_or("no goal for what blocks the part")?;
    let wholes: Vec<&str> = seen
        .links
        .iter()
        .filter(|link| link.source == goal.id && link.relation == Relation::PartOf)
        .map(|link| link.target.as_str())
        .collect();
    assert_eq!(wholes, [target.as_str()]);
    Ok(())
}
