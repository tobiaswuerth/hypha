use core::slice;
use std::collections::BTreeMap;

use hypha_domain::answers::{Code, Failure};
use hypha_domain::kinds::Kind;
use hypha_domain::obstacles::served;
use hypha_domain::places::{anchored, circular, closed, kept, loose, nested, placed};
use hypha_domain::relations::Relation;
use hypha_domain::statuses::Status;
use hypha_domain::tidy::mess;
use hypha_domain::values::{HUMAN, Link, Node};

fn made(id: &str, kind: Kind, status: Status, author: &str) -> Node {
    Node {
        status,
        author: author.to_owned(),
        ..Node::new(id, kind, "Step")
    }
}

fn names(nodes: &[Node]) -> Vec<&str> {
    nodes.iter().map(|node| node.id.as_str()).collect()
}

#[test]
fn a_chain_is_anchored_by_a_goal_or_task_the_human_made_and_by_nothing_else() {
    let human_goal = made("g-0001", Kind::Goal, Status::Open, HUMAN);
    let human_task = made("t-0001", Kind::Task, Status::Done, HUMAN);
    let agent_goal = made("g-0002", Kind::Goal, Status::Open, "a");
    let human_finding = made("f-0001", Kind::Finding, Status::Stated, HUMAN);
    assert!(anchored(&[agent_goal.clone(), human_goal]));
    assert!(anchored(&[human_task]));
    assert!(!anchored(&[agent_goal, human_finding]));
    assert!(!anchored(&[]));
}

fn told(result: Result<(), Failure>) -> String {
    result.err().map_or_else(String::new, |failure| failure.message)
}

#[test]
fn an_agent_names_a_parent_for_each_goal_or_task_and_the_human_need_not() {
    for kind in [Kind::Goal, Kind::Task] {
        let bare = placed("a", kind, None).err().map(|failure| failure.code);
        assert_eq!(bare, Some(Code::Refused), "{kind}");
        assert_eq!(placed("a", kind, Some("g-0001")), Ok(()));
        assert_eq!(placed(HUMAN, kind, None), Ok(()));
    }
    for kind in [
        Kind::Finding,
        Kind::Question,
        Kind::Decision,
        Kind::Hint,
        Kind::Summary,
        Kind::Hypothesis,
    ] {
        assert_eq!(placed("a", kind, None), Ok(()), "{kind}");
    }
}

#[test]
fn an_agent_hangs_a_goal_or_task_only_under_an_open_goal_or_task_that_reaches_the_human() {
    let human_goal = made("g-0001", Kind::Goal, Status::Open, HUMAN);
    let agent_goal = made("g-0002", Kind::Goal, Status::Open, "a");
    let task = made("t-0001", Kind::Task, Status::Open, "a");
    let question = made("q-0001", Kind::Question, Status::Open, "a");
    let both = [agent_goal.clone(), human_goal.clone()];
    assert_eq!(nested("a", &task, &agent_goal, &both), Ok(()));
    assert_eq!(nested(HUMAN, &task, &question, &[]), Ok(()));
    assert_eq!(nested("a", &question, &question, &[]), Ok(()));
    let stray = told(nested("a", &task, &agent_goal, slice::from_ref(&agent_goal)));
    assert!(
        stray.starts_with("g-0002 is part of no goal the human set, so a task "),
        "{stray}"
    );
    let asked = told(nested("a", &task, &question, slice::from_ref(&human_goal)));
    assert_eq!(
        asked,
        "q-0001 is a question: a goal or task of an agent is part of a goal or task"
    );
    let theirs = told(nested("a", &human_goal, &agent_goal, &both));
    assert_eq!(theirs, "g-0001 is a goal the human set: only the human places it");
    let met = made("g-0001", Kind::Goal, Status::Met, HUMAN);
    let over = told(nested("a", &task, &met, slice::from_ref(&met)));
    assert!(
        over.starts_with("g-0001 is met: an agent places goals and tasks only under open goals"),
        "{over}"
    );
    let dropped = made("g-0001", Kind::Goal, Status::Dropped, HUMAN);
    let under = told(nested("a", &task, &agent_goal, &[agent_goal.clone(), dropped.clone()]));
    assert!(
        under.starts_with("g-0002 is under g-0001, which is dropped: "),
        "{under}"
    );
    let later = made("g-0001", Kind::Goal, Status::Later, HUMAN);
    assert_eq!(nested("a", &task, &later, slice::from_ref(&later)), Ok(()));
    assert_eq!(closed(&[task.clone(), dropped.clone()]), Some(&dropped));
    let parked = made("t-0001", Kind::Task, Status::Done, HUMAN);
    assert_eq!(closed(&[parked, later]), None);
    let blocked = told(served(&task, &[task.clone(), dropped]));
    assert_eq!(
        blocked,
        "t-0001 serves g-0001, which is dropped: hand it back without --blocked"
    );
    assert_eq!(served(&task, &[task.clone(), human_goal]), Ok(()));
}

#[test]
fn an_agent_strands_no_goal_or_task_by_an_unlink_and_places_no_goal_of_the_human() {
    let task = made("t-0001", Kind::Task, Status::Open, "a");
    let goal = made("g-0002", Kind::Goal, Status::Open, "a");
    let watched = [
        (goal.clone(), true, false),
        (task.clone(), true, false),
        (task.clone(), false, false),
    ];
    assert_eq!(
        kept("a", &goal, &watched)
            .err()
            .map(|failure| (failure.code, failure.message)),
        Some((
            Code::Refused,
            "g-0002, t-0001 would be part of no goal the human set: put it under another in the same call with --link \
             part_of:<goal>"
                .to_owned()
        ))
    );
    assert_eq!(kept("a", &goal, &[(task.clone(), true, true)]), Ok(()));
    assert_eq!(kept(HUMAN, &goal, &watched), Ok(()));
    let human_goal = made("g-0001", Kind::Goal, Status::Open, HUMAN);
    assert_eq!(
        told(kept("a", &human_goal, &[])),
        "g-0001 is a goal the human set: only the human places it"
    );
    assert_eq!(kept("a", &made("t-0002", Kind::Task, Status::Open, HUMAN), &[]), Ok(()));
}

#[test]
fn a_part_of_link_that_would_make_a_node_part_of_itself_is_refused() {
    let parts = [
        Link::new("g-0002", Relation::PartOf, "g-0001"),
        Link::new("g-0003", Relation::PartOf, "g-0002"),
        Link::new("g-0003", Relation::Blocks, "g-0004"),
        Link::new("g-0004", Relation::PartOf, "g-0003"),
    ];
    assert_eq!(
        told(circular(&parts, &Link::new("g-0001", Relation::PartOf, "g-0003"))),
        "g-0001 part_of g-0003 would close a circle: g-0003 is part of g-0001 already"
    );
    assert_eq!(
        circular(&parts, &Link::new("g-0003", Relation::PartOf, "g-0001")),
        Ok(())
    );
    assert_eq!(
        circular(&parts, &Link::new("g-0001", Relation::PartOf, "g-0005")),
        Ok(())
    );
    assert_eq!(
        circular(&parts, &Link::new("g-0004", Relation::PartOf, "g-0001")),
        Ok(())
    );
    assert_eq!(
        circular(&parts, &Link::new("g-0004", Relation::PartOf, "g-0003")),
        Ok(())
    );
}

#[test]
fn a_goal_or_task_an_agent_made_that_is_part_of_no_goal_or_task_is_loose() {
    let nodes = [
        made("g-0001", Kind::Goal, Status::Open, HUMAN),
        made("t-0001", Kind::Task, Status::Open, "a"),
        made("t-0002", Kind::Task, Status::Open, "a"),
        made("g-0002", Kind::Goal, Status::Later, "a"),
        made("t-0003", Kind::Task, Status::Open, "a"),
        made("g-0003", Kind::Goal, Status::Met, "a"),
        made("g-0004", Kind::Goal, Status::Dropped, "a"),
        made("t-0004", Kind::Task, Status::Open, HUMAN),
        made("t-0005", Kind::Task, Status::Done, "a"),
        made("f-0001", Kind::Finding, Status::Stated, "a"),
        made("t-0006", Kind::Task, Status::Open, "a"),
        made("t-0007", Kind::Task, Status::Open, "a"),
    ];
    let links = [
        Link::new("t-0001", Relation::PartOf, "g-0001"),
        Link::new("t-0003", Relation::PartOf, "g-0002"),
        Link::new("t-0006", Relation::PartOf, "f-0001"),
        Link::new("t-0007", Relation::PartOf, "t-0004"),
        Link::new("t-0002", Relation::DerivedFrom, "g-0001"),
    ];
    let found = loose(&nodes, &links);
    assert_eq!(names(&found), ["t-0002", "g-0002", "t-0005", "t-0006"]);
    let messed = mess(&nodes, &links, &[], &BTreeMap::new(), 10);
    assert_eq!(messed.loose, found);
    assert_eq!(messed.items(), 4);
}
