use std::collections::BTreeMap;

use hypha_domain::audit::contradictions;
use hypha_domain::kinds::Kind;
use hypha_domain::policy::USUAL;
use hypha_domain::profiles::TIDY;
use hypha_domain::relations::Relation;
use hypha_domain::statuses::Status;
use hypha_domain::tidy::{
    Behind, Marked, Mess, REVIEW_CLEARED, changed, crowded, duplicates, marked, mess, messy, moot, parked, tidies,
};
use hypha_domain::values::{Change, Job, Link, Node, Operation};

fn finding(id: &str, status: Status, area: &str) -> Node {
    Node {
        status,
        area: area.to_owned(),
        ..Node::new(id, Kind::Finding, "Tables parse")
    }
}

fn flagged(id: &str, status: Status) -> Node {
    Node {
        review: true,
        ..finding(id, status, "")
    }
}

fn step(id: &str, kind: Kind, status: Status) -> Node {
    Node {
        status,
        ..Node::new(id, kind, "Step")
    }
}

fn pair(left: &str, right: &str) -> (String, String) {
    (left.to_owned(), right.to_owned())
}

fn ids(sets: &[Vec<Node>]) -> Vec<Vec<&str>> {
    sets.iter().map(|set| names(set)).collect()
}

fn names(nodes: &[Node]) -> Vec<&str> {
    nodes.iter().map(|node| node.id.as_str()).collect()
}

fn tidy_job(ended_at: i64, ended_seq: i64) -> Job {
    Job {
        ended_at,
        ended_seq,
        ..Job::new("a", TIDY.name, "", 10)
    }
}

#[test]
fn findings_in_the_same_area_that_the_check_for_similar_nodes_pairs_make_one_set() {
    let nodes = [
        finding("f-0001", Status::Stated, "parser"),
        finding("f-0002", Status::Verified, "parser"),
        finding("f-0003", Status::Stated, "parser"),
        finding("f-0004", Status::Stated, "writer"),
        finding("f-0005", Status::Stated, "writer"),
    ];
    let found = duplicates(
        &nodes,
        &[
            pair("f-0001", "f-0002"),
            pair("f-0003", "f-0002"),
            pair("f-0004", "f-0005"),
        ],
    );
    assert_eq!(
        ids(&found),
        [vec!["f-0001", "f-0002", "f-0003"], vec!["f-0004", "f-0005"]]
    );
}

#[test]
fn a_pair_across_areas_or_with_a_node_that_does_not_hold_or_is_no_finding_joins_no_set() {
    let nodes = [
        finding("f-0001", Status::Stated, "parser"),
        finding("f-0002", Status::Stated, "writer"),
        finding("f-0003", Status::Superseded, "parser"),
        finding("f-0004", Status::Retracted, "parser"),
        step("t-0001", Kind::Task, Status::Open),
        finding("f-0005", Status::Stated, "parser"),
    ];
    let found = duplicates(
        &nodes,
        &[
            pair("f-0001", "f-0002"),
            pair("f-0001", "f-0003"),
            pair("f-0001", "f-0004"),
            pair("f-0001", "t-0001"),
            pair("f-0001", "f-0001"),
            pair("f-0001", "f-9999"),
            pair("f-0005", "f-0005"),
        ],
    );
    assert_eq!(ids(&found), Vec::<Vec<&str>>::new());
}

#[test]
fn an_open_task_of_a_goal_that_is_met_or_dropped_is_moot() {
    let nodes = [
        step("g-0001", Kind::Goal, Status::Met),
        step("g-0002", Kind::Goal, Status::Dropped),
        step("g-0003", Kind::Goal, Status::Open),
        step("t-0001", Kind::Task, Status::Open),
        step("t-0002", Kind::Task, Status::Open),
        step("t-0003", Kind::Task, Status::Done),
        step("t-0004", Kind::Task, Status::Open),
        step("t-0005", Kind::Task, Status::Open),
        step("t-0006", Kind::Task, Status::Claimed),
        step("t-0007", Kind::Task, Status::Open),
    ];
    let parts = [
        Link::new("t-0001", Relation::PartOf, "g-0001"),
        Link::new("t-0002", Relation::PartOf, "g-0002"),
        Link::new("t-0003", Relation::PartOf, "g-0001"),
        Link::new("t-0004", Relation::PartOf, "g-0001"),
        Link::new("t-0004", Relation::PartOf, "g-0003"),
        Link::new("t-0005", Relation::PartOf, "t-0004"),
        Link::new("t-0006", Relation::PartOf, "g-0001"),
        Link::new("t-0001", Relation::PartOf, "g-0002"),
        Link::new("t-0007", Relation::Blocks, "g-0001"),
    ];
    assert_eq!(names(&moot(&nodes, &parts)), ["t-0001", "t-0002"]);
}

#[test]
fn an_open_task_of_a_later_goal_is_parked_with_it_and_never_moot() {
    let nodes = [
        step("g-0001", Kind::Goal, Status::Later),
        step("g-0002", Kind::Goal, Status::Open),
        step("g-0003", Kind::Goal, Status::Met),
        step("t-0001", Kind::Task, Status::Open),
        step("t-0002", Kind::Task, Status::Open),
        step("t-0003", Kind::Task, Status::Open),
        step("t-0004", Kind::Task, Status::Done),
        step("t-0005", Kind::Task, Status::Open),
        step("t-0006", Kind::Task, Status::Open),
    ];
    let parts = [
        Link::new("t-0001", Relation::PartOf, "g-0001"),
        Link::new("t-0002", Relation::PartOf, "g-0001"),
        Link::new("t-0002", Relation::PartOf, "g-0002"),
        Link::new("t-0003", Relation::PartOf, "g-0001"),
        Link::new("t-0003", Relation::PartOf, "g-0003"),
        Link::new("t-0004", Relation::PartOf, "g-0001"),
        Link::new("t-0005", Relation::PartOf, "g-0003"),
        Link::new("t-0006", Relation::PartOf, "t-0001"),
    ];
    assert_eq!(names(&parked(&nodes, &parts)), ["t-0001", "t-0003"]);
    assert_eq!(names(&moot(&nodes, &parts)), ["t-0005"]);
}

#[test]
fn a_current_node_that_current_nodes_both_support_and_oppose_is_contradicted() {
    let nodes = [
        finding("f-0001", Status::Stated, ""),
        finding("f-0002", Status::Stated, ""),
        finding("f-0003", Status::Verified, ""),
        finding("f-0004", Status::Retracted, ""),
        finding("f-0005", Status::Stated, ""),
    ];
    let links = [
        Link::new("f-0002", Relation::Supports, "f-0001"),
        Link::new("f-0003", Relation::Opposes, "f-0001"),
        Link::new("f-0002", Relation::Supports, "f-0004"),
        Link::new("f-0003", Relation::Opposes, "f-0004"),
        Link::new("f-0002", Relation::Supports, "f-0005"),
    ];
    let audited: Vec<&str> = contradictions(&nodes, &links)
        .iter()
        .map(|node| node.id.as_str())
        .collect();
    assert_eq!(audited, ["f-0001", "f-0004"]);
    let found = mess(&nodes, &links, &[], &BTreeMap::new(), 10);
    assert_eq!(names(&found.contradicted), ["f-0001"]);
}

#[test]
fn the_mess_counts_each_set_each_moot_task_each_contradicted_node_each_marked_node_each_area_behind_its_summary_and_each_loose_node_once()
 {
    let found = Mess {
        duplicates: vec![vec![
            finding("f-0001", Status::Stated, ""),
            finding("f-0002", Status::Stated, ""),
        ]],
        moot: vec![step("t-0001", Kind::Task, Status::Open)],
        contradicted: vec![finding("f-0003", Status::Stated, "")],
        marked: vec![Marked {
            node: flagged("f-0004", Status::Stated),
            cause: String::new(),
        }],
        behind: vec![Behind {
            area: "parser".to_owned(),
            summary: None,
            newer: 12,
        }],
        loose: vec![step("t-0002", Kind::Task, Status::Open)],
        project: None,
    };
    assert_eq!((found.items(), found.lag()), (6, 12));
    assert_eq!(Mess::default().items(), 0);
}

#[test]
fn the_graph_is_messy_from_as_many_items_as_the_policy_asks() {
    assert!(!messy(4, 5));
    assert!(messy(5, 5));
    assert!(messy(6, 5));
    assert!(!messy(1, 2));
    assert!(messy(2, 2));
}

#[test]
fn a_tidy_run_is_not_called_again_until_the_graph_changed_since_the_last_one_ended() {
    assert!(changed(&[], 0));
    assert!(!changed(&[tidy_job(50, 7)], 7));
    assert!(changed(&[tidy_job(50, 7)], 8));
    assert!(!changed(&[tidy_job(50, 3), tidy_job(60, 7)], 7));
    assert!(changed(&[tidy_job(50, 9), tidy_job(60, 7)], 10));
}

#[test]
fn only_a_tidy_run_that_has_ended_counts_for_the_last_tidy() {
    assert!(changed(&[tidy_job(0, 0)], 1));
    let planning = Job {
        ended_at: 50,
        ended_seq: 7,
        ..Job::new("a", "plan", "", 10)
    };
    assert!(changed(&[planning], 7));
}

#[test]
fn a_tidy_run_is_counted_by_the_nodes_it_retired_and_the_marks_it_cleared() {
    let change = |operation: Operation, detail: &str| Change {
        seq: 1,
        at: 1,
        actor: "a".to_owned(),
        entity: "f-0001".to_owned(),
        operation,
        detail: detail.to_owned(),
    };
    for operation in [Operation::Status, Operation::Retract, Operation::Supersede] {
        assert!(tidies(&change(operation, "")), "{operation:?}");
    }
    assert!(tidies(&change(Operation::Edit, REVIEW_CLEARED)));
    assert!(tidies(&change(Operation::Link, "part_of g-0001")));
    assert!(!tidies(&change(Operation::Link, "relates g-0001")));
    for operation in [
        Operation::Add,
        Operation::Edit,
        Operation::Link,
        Operation::Verify,
        Operation::Claim,
    ] {
        assert!(!tidies(&change(operation, "title")), "{operation:?}");
    }
}

#[test]
fn a_node_marked_for_review_is_a_mess_item_until_it_is_cleared_or_gone() {
    let flag = |id: &str, status: Status| flagged(id, status);
    let nodes = [
        flag("f-0001", Status::Stated),
        flag("f-0002", Status::Retracted),
        Node {
            review: false,
            ..flag("f-0003", Status::Stated)
        },
        flag("t-0004", Status::Open),
        flag("f-0005", Status::Superseded),
    ];
    let causes = BTreeMap::from([("f-0001".to_owned(), "f-0009 was retracted".to_owned())]);
    let found = marked(&nodes, &causes);
    let told: Vec<(&str, &str)> = found
        .iter()
        .map(|each| (each.node.id.as_str(), each.cause.as_str()))
        .collect();
    assert_eq!(told, [("f-0001", "f-0009 was retracted"), ("t-0004", "")]);
    assert_eq!(mess(&nodes, &[], &[], &causes, 10).marked, found);
}

#[test]
fn a_mess_is_crowded_from_twice_the_items_or_an_area_twice_the_summary_threshold_behind() {
    assert!(!crowded(9, 19, &USUAL));
    assert!(crowded(10, 0, &USUAL));
    assert!(crowded(0, 20, &USUAL));
    assert!(!crowded(0, 0, &USUAL));
}

#[test]
fn an_area_that_gained_ten_nodes_since_its_summary_is_behind_it_and_a_new_summary_counts_for_the_run() {
    let task = |id: &str, seq: i64| Node {
        area: "parser/rows".to_owned(),
        created_seq: seq,
        ..step(id, Kind::Task, Status::Done)
    };
    let summary = Node {
        area: "parser/rows".to_owned(),
        created_seq: 1,
        ..step("s-0001", Kind::Summary, Status::Current)
    };
    let mut nodes: Vec<Node> = (0..10).map(|at| task(&format!("t-{at:04}"), at + 2)).collect();
    nodes.push(summary.clone());
    let found = mess(&nodes, &[], &[], &BTreeMap::new(), 10);
    let told: Vec<(&str, usize, Option<&str>)> = found
        .behind
        .iter()
        .map(|each| {
            (
                each.area.as_str(),
                each.newer,
                each.summary.as_ref().map(|node| node.id.as_str()),
            )
        })
        .collect();
    assert_eq!(told, [("parser/rows", 10, Some("s-0001"))]);
    assert_eq!(mess(&nodes, &[], &[], &BTreeMap::new(), 11).behind, Vec::new());
    let written = |entity: &str, operation: Operation| Change {
        seq: 1,
        at: 1,
        actor: "a".to_owned(),
        entity: entity.to_owned(),
        operation,
        detail: String::new(),
    };
    assert!(tidies(&written("s-0002", Operation::Add)));
    assert!(!tidies(&written("f-0002", Operation::Add)));
}
