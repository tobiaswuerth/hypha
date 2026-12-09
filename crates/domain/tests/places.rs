use std::collections::BTreeMap;

use hypha_domain::answers::Code;
use hypha_domain::kinds::Kind;
use hypha_domain::places::{anchored, kept, loose, placed};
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

#[test]
fn an_agent_adds_a_goal_or_task_only_under_what_the_human_set_and_the_human_anywhere() {
    let human_goal = made("g-0001", Kind::Goal, Status::Open, HUMAN);
    let agent_goal = made("g-0002", Kind::Goal, Status::Open, "a");
    for kind in [Kind::Goal, Kind::Task] {
        let bare = placed("a", kind, None, &[]).err().map(|failure| failure.code);
        assert_eq!(bare, Some(Code::Refused), "{kind}");
        let stray = placed("a", kind, Some("g-0002"), core::slice::from_ref(&agent_goal)).err();
        let said = stray.map_or_else(String::new, |failure| failure.message);
        assert!(
            said.starts_with("g-0002 is part of no goal the human set, so a "),
            "{said}"
        );
        assert_eq!(
            placed("a", kind, Some("g-0002"), &[agent_goal.clone(), human_goal.clone()]),
            Ok(())
        );
        assert_eq!(placed(HUMAN, kind, None, &[]), Ok(()));
    }
    for kind in [
        Kind::Finding,
        Kind::Question,
        Kind::Decision,
        Kind::Hint,
        Kind::Summary,
        Kind::Hypothesis,
    ] {
        assert_eq!(placed("a", kind, None, &[]), Ok(()), "{kind}");
    }
}

#[test]
fn an_agent_keeps_a_goal_or_task_under_what_the_human_set_and_the_human_need_not() {
    let task = made("t-0001", Kind::Task, Status::Open, HUMAN);
    let human_goal = made("g-0001", Kind::Goal, Status::Open, HUMAN);
    let refused = kept("a", &task, &[]).err();
    assert_eq!(
        refused.map(|failure| (failure.code, failure.message)),
        Some((
            Code::Refused,
            "t-0001 would be part of no goal the human set: put it under another in the same call with --link \
             part_of:<goal>"
                .to_owned()
        ))
    );
    assert_eq!(kept("a", &task, &[human_goal]), Ok(()));
    assert_eq!(kept(HUMAN, &task, &[]), Ok(()));
    let finding = made("f-0001", Kind::Finding, Status::Stated, "a");
    assert_eq!(kept("a", &finding, &[]), Ok(()));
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
