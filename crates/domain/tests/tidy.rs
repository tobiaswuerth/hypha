use hypha_domain::audit::contradictions;
use hypha_domain::kinds::Kind;
use hypha_domain::profiles::TIDY;
use hypha_domain::relations::Relation;
use hypha_domain::render::tidy::{MOST_LISTED, matter};
use hypha_domain::statuses::Status;
use hypha_domain::tidy::{MOST_TIDIED, Mess, TIDY_AT, changed, duplicates, mess, messy, moot, parked, tidies};
use hypha_domain::values::{Job, Link, Node, Operation};

fn finding(id: &str, status: Status, area: &str) -> Node {
    Node {
        status,
        area: area.to_owned(),
        ..Node::new(id, Kind::Finding, "Tables parse")
    }
}

fn cited(id: &str, status: Status, refs: &str) -> Node {
    Node {
        refs: vec![refs.to_owned()],
        ..finding(id, status, "parser")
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
    let found = mess(&nodes, &links, &[]);
    assert_eq!(names(&found.contradicted), ["f-0001"]);
}

#[test]
fn the_mess_counts_each_set_each_moot_task_and_each_contradicted_node_once() {
    let found = Mess {
        duplicates: vec![vec![
            finding("f-0001", Status::Stated, ""),
            finding("f-0002", Status::Stated, ""),
        ]],
        moot: vec![step("t-0001", Kind::Task, Status::Open)],
        contradicted: vec![finding("f-0003", Status::Stated, "")],
    };
    assert_eq!(found.items(), 3);
    assert_eq!(Mess::default().items(), 0);
}

#[test]
fn the_graph_is_messy_from_five_items_on() {
    assert_eq!(TIDY_AT, 5);
    assert_eq!(MOST_TIDIED, 20);
    assert!(!messy(TIDY_AT - 1));
    assert!(messy(TIDY_AT));
    assert!(messy(TIDY_AT + 1));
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
fn a_tidy_run_is_counted_by_the_nodes_it_retired() {
    for operation in [Operation::Status, Operation::Retract, Operation::Supersede] {
        assert!(tidies(operation), "{operation:?}");
    }
    for operation in [
        Operation::Add,
        Operation::Edit,
        Operation::Link,
        Operation::Verify,
        Operation::Claim,
    ] {
        assert!(!tidies(operation), "{operation:?}");
    }
}

#[test]
fn a_tidy_brief_lists_each_set_each_moot_task_and_each_contradiction_by_id_and_title() {
    let found = Mess {
        duplicates: vec![vec![
            cited("f-0001", Status::Stated, "src/a.rs#L1"),
            cited("f-0002", Status::Verified, "src/b.rs#L2"),
        ]],
        moot: vec![step("t-0001", Kind::Task, Status::Open)],
        contradicted: vec![finding("f-0003", Status::Stated, "")],
    };
    assert_eq!(
        matter(&found),
        "3 items to tidy\n\
         \n\
         DUPLICATES  findings of one area that say the same: merge each set into one finding\n\
         set 1\n\
         - f-0001 finding stated parser \"Tables parse\" · refs src/a.rs#L1\n\
         - f-0002 finding verified parser \"Tables parse\" · refs src/b.rs#L2\n\
         \n\
         MOOT TASKS  open tasks of a goal that is met or dropped\n\
         - t-0001 task open \"Step\"\n\
         \n\
         CONTRADICTED  current nodes that current nodes both support and oppose\n\
         - f-0003 finding stated \"Tables parse\"\n"
    );
}

#[test]
fn a_tidy_brief_leaves_out_what_is_missing_and_cuts_each_list() {
    let moot: Vec<Node> = (0..=MOST_LISTED)
        .map(|place| step(&format!("t-{place:04}"), Kind::Task, Status::Open))
        .collect();
    let text = matter(&Mess {
        moot,
        ..Mess::default()
    });
    assert!(text.starts_with("11 items to tidy\n\nMOOT TASKS  "), "{text}");
    assert!(!text.contains("DUPLICATES"), "{text}");
    assert!(!text.contains("CONTRADICTED"), "{text}");
    assert!(text.contains("- t-0009 task open"), "{text}");
    assert!(!text.contains("t-0010"), "{text}");
    assert!(text.ends_with("- 1 more: the next tidy run lists them\n"), "{text}");
    let sets: Vec<Vec<Node>> = (0..=MOST_LISTED)
        .map(|place| {
            vec![
                cited(&format!("f-{place:04}"), Status::Stated, "a"),
                finding("f-9999", Status::Stated, "parser"),
            ]
        })
        .collect();
    let many = matter(&Mess {
        duplicates: sets,
        ..Mess::default()
    });
    assert!(many.contains("set 10\n"), "{many}");
    assert!(!many.contains("set 11\n"), "{many}");
    assert!(
        many.contains("- f-9999 finding stated parser \"Tables parse\"\n"),
        "{many}"
    );
    assert!(many.ends_with("- 1 more: the next tidy run lists them\n"), "{many}");
}
