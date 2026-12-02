use std::collections::BTreeMap;
use std::error::Error;

use hypha_domain::ago::{HOUR, MINUTE};
use hypha_domain::audit::{BEHIND_NODES, Concern, IDLE_SECONDS, Survey, TROUBLES, Trouble, audit, lag};
use hypha_domain::kinds::Kind;
use hypha_domain::relations::Relation;
use hypha_domain::statuses::Status;
use hypha_domain::values::{Claim, Link, Node};

const NOW: i64 = 200_000;

fn node(id: &str, kind: Kind, status: Status) -> Node {
    Node {
        status,
        refs: vec!["src/a.rs#L1".to_owned()],
        created_at: NOW,
        updated_at: NOW,
        ..Node::new(id, kind, "Step")
    }
}

fn claimed(id: &str, owner: &str, lease_until: i64, taken_at: i64) -> Node {
    Node {
        claim: Some(Claim {
            owner: owner.to_owned(),
            session: 0,
            lease_until,
            taken_at,
        }),
        ..node(id, Kind::Task, Status::Claimed)
    }
}

fn found(survey: &Survey, trouble: Trouble) -> Vec<(String, String)> {
    audit(survey)
        .into_iter()
        .filter(|concern| concern.trouble == trouble)
        .map(|concern| (concern.subject, concern.command))
        .collect()
}

fn pair(subject: &str, command: &str) -> (String, String) {
    (subject.to_owned(), command.to_owned())
}

fn survey(nodes: Vec<Node>, links: Vec<Link>) -> Survey {
    Survey {
        nodes,
        links,
        actor: "a".to_owned(),
        now: NOW,
        ..Survey::default()
    }
}

#[test]
fn marked_nodes_carry_their_cause_and_findings_without_evidence_are_named() {
    let flagged = |id: &str| Node {
        review: true,
        ..node(id, Kind::Task, Status::Open)
    };
    let bare = Node {
        refs: Vec::new(),
        ..node("f-1", Kind::Finding, Status::Stated)
    };
    let sourced = Node {
        refs: Vec::new(),
        ..node("f-2", Kind::Finding, Status::Stated)
    };
    let mut checked = survey(
        vec![
            flagged("t-1"),
            flagged("t-2"),
            bare,
            sourced,
            node("f-3", Kind::Finding, Status::Stated),
        ],
        vec![Link::new("f-2", Relation::DerivedFrom, "f-3")],
    );
    checked.causes = BTreeMap::from([("t-1".to_owned(), "f-9 was retracted: wrong".to_owned())]);
    assert_eq!(
        found(&checked, Trouble::Marked),
        [
            pair(
                "t-1 task open \"Step\" · f-9 was retracted: wrong",
                "hypha update t-1 --reviewed"
            ),
            pair("t-2 task open \"Step\"", "hypha update t-2 --reviewed"),
        ]
    );
    assert_eq!(
        found(&checked, Trouble::Unproven),
        [pair(
            "f-1 finding stated \"Step\"",
            "hypha update f-1 --refs <file#L10-20>"
        )]
    );
}

#[test]
fn findings_of_done_tasks_wait_for_another_agent_and_own_tests_are_listed_apart() {
    let nodes = vec![
        node("t-1", Kind::Task, Status::Done),
        node("t-2", Kind::Task, Status::Open),
        node("f-1", Kind::Finding, Status::Stated),
        node("f-2", Kind::Finding, Status::Stated),
        node("f-3", Kind::Finding, Status::Verified),
        node("f-4", Kind::Finding, Status::Verified),
        node("f-5", Kind::Finding, Status::Stated),
    ];
    let links = vec![
        Link::new("f-1", Relation::DerivedFrom, "t-1"),
        Link::new("f-2", Relation::DerivedFrom, "t-2"),
        Link::new("f-3", Relation::DerivedFrom, "t-1"),
    ];
    let mut checked = survey(nodes, links);
    checked.verified = BTreeMap::from([
        ("f-3".to_owned(), "own test parse_spans".to_owned()),
        ("f-4".to_owned(), "test parse_fonts".to_owned()),
        ("f-5".to_owned(), "own test parse_cells".to_owned()),
    ]);
    assert_eq!(
        found(&checked, Trouble::Unverified),
        [pair(
            "f-1 finding stated \"Step\" · from t-1",
            "hypha update f-1 --status verified"
        )]
    );
    assert_eq!(
        found(&checked, Trouble::SelfVerified),
        [pair(
            "f-3 finding verified \"Step\" · verified by own test parse_spans",
            "hypha show f-3"
        )]
    );
}

#[test]
fn a_node_both_supported_and_opposed_is_a_contradiction() {
    let nodes = vec![
        node("hy-1", Kind::Hypothesis, Status::Open),
        node("hy-2", Kind::Hypothesis, Status::Open),
        node("f-1", Kind::Finding, Status::Stated),
        node("f-2", Kind::Finding, Status::Stated),
    ];
    let links = vec![
        Link::new("f-1", Relation::Supports, "hy-1"),
        Link::new("f-2", Relation::Opposes, "hy-1"),
        Link::new("f-1", Relation::Supports, "hy-2"),
    ];
    assert_eq!(
        found(&survey(nodes, links), Trouble::Contradicted),
        [pair(
            "hy-1 hypothesis open \"Step\"",
            "hypha find --linked hy-1 --relation opposes"
        )]
    );
}

#[test]
fn a_live_claim_of_another_without_a_checkpoint_for_an_hour_is_stale() {
    let later = NOW + 10 * MINUTE;
    let nodes = vec![
        claimed("t-1", "b", later, NOW - 3 * HOUR),
        claimed("t-2", "b", later, NOW - 3 * HOUR),
        claimed("t-3", "a", later, NOW - 3 * HOUR),
        claimed("t-4", "b", NOW - HOUR, NOW - 3 * HOUR),
    ];
    let mut checked = survey(nodes, Vec::new());
    checked.checkpoints = BTreeMap::from([("t-2".to_owned(), NOW - 10 * MINUTE)]);
    assert_eq!(
        found(&checked, Trouble::Stale),
        [pair("b on t-1, no checkpoint for 3 h", "hypha next --task t-1")]
    );
    checked.human = true;
    let freeing = pair("b on t-1, no checkpoint for 3 h", "hypha update t-1 --status open");
    assert_eq!(found(&checked, Trouble::Stale), [freeing]);
}

#[test]
fn an_open_hypothesis_without_a_criterion_or_a_test_is_untested() {
    let criterion = Node {
        criterion: "20 samples parse".to_owned(),
        ..node("hy-2", Kind::Hypothesis, Status::Open)
    };
    let nodes = vec![
        node("hy-1", Kind::Hypothesis, Status::Open),
        criterion,
        node("hy-3", Kind::Hypothesis, Status::Open),
        node("hy-4", Kind::Hypothesis, Status::Supported),
        node("t-1", Kind::Task, Status::Open),
    ];
    let links = vec![Link::new("t-1", Relation::Tests, "hy-3")];
    assert_eq!(
        found(&survey(nodes, links), Trouble::Untested),
        [pair(
            "hy-1 hypothesis open \"Step\"",
            "hypha add task \"<how to test it>\" --link tests:hy-1"
        )]
    );
}

#[test]
fn a_ready_task_nobody_touched_for_a_day_is_idle() {
    let old = |id: &str| Node {
        updated_at: NOW - IDLE_SECONDS,
        ..node(id, Kind::Task, Status::Open)
    };
    let nodes = vec![
        old("t-1"),
        old("t-2"),
        node("t-3", Kind::Task, Status::Open),
        node("t-4", Kind::Task, Status::Done),
    ];
    let links = vec![
        Link::new("t-3", Relation::Blocks, "t-2"),
        Link::new("t-4", Relation::Blocks, "t-1"),
    ];
    let mut idle = survey(nodes, links);
    let subject = "t-1 task open \"Step\" · untouched for 1 d";
    assert_eq!(found(&idle, Trouble::Idle), [pair(subject, "hypha next --task t-1")]);
    idle.human = true;
    let taking = pair(subject, "HYPHA_AGENT=human hypha next --task t-1");
    assert_eq!(found(&idle, Trouble::Idle), [taking]);
}

#[test]
fn an_open_goal_whose_tasks_are_all_settled_waits_for_its_criterion() {
    let nodes = vec![
        node("g-1", Kind::Goal, Status::Open),
        node("g-2", Kind::Goal, Status::Open),
        node("g-3", Kind::Goal, Status::Open),
        node("g-4", Kind::Goal, Status::Met),
        node("t-1", Kind::Task, Status::Done),
        node("t-2", Kind::Task, Status::Dropped),
        node("t-3", Kind::Task, Status::Claimed),
        node("t-4", Kind::Task, Status::Done),
        node("t-5", Kind::Task, Status::Done),
        node("q-1", Kind::Question, Status::Open),
    ];
    let links = vec![
        Link::new("t-1", Relation::PartOf, "g-1"),
        Link::new("t-2", Relation::PartOf, "g-1"),
        Link::new("q-1", Relation::PartOf, "g-1"),
        Link::new("t-3", Relation::PartOf, "g-2"),
        Link::new("t-4", Relation::PartOf, "g-2"),
        Link::new("t-5", Relation::PartOf, "g-4"),
    ];
    assert_eq!(
        found(&survey(nodes, links), Trouble::Settled),
        [pair(
            "g-1 goal open \"Step\" · 2 of 2 tasks settled; check its criterion",
            "hypha update g-1 --status met"
        )]
    );
}

#[test]
fn the_lag_of_an_area_counts_the_nodes_within_it_since_its_newest_current_summary() {
    let mut nodes: Vec<Node> = (3..6)
        .map(|seq| Node {
            area: "ingest/pdf".to_owned(),
            created_seq: seq,
            ..node(&format!("t-{seq}"), Kind::Task, Status::Open)
        })
        .collect();
    let summary = Node {
        area: "ingest".to_owned(),
        created_seq: 4,
        ..node("s-1", Kind::Summary, Status::Current)
    };
    nodes.push(summary.clone());
    assert_eq!(lag(&nodes, "ingest"), (Some(&summary), 1));
    assert_eq!(lag(&nodes, "ingest/pdf"), (None, 3));
    assert_eq!(lag(&nodes, "eval"), (None, 0));
}

#[test]
fn an_area_with_ten_nodes_past_its_summary_or_without_one_needs_a_summary_unless_one_is_planned()
-> Result<(), Box<dyn Error>> {
    let mut nodes = Vec::new();
    for (area, count) in [
        ("eval", BEHIND_NODES),
        ("ingest", BEHIND_NODES),
        ("ops", BEHIND_NODES),
        ("misc", 3),
    ] {
        for place in 0..count {
            let seq = i64::try_from(place)?;
            nodes.push(Node {
                area: format!("{area}/x"),
                created_seq: seq + 2,
                ..node(&format!("t-{area}{place}"), Kind::Task, Status::Done)
            });
        }
    }
    let summary = |id: &str, area: &str| Node {
        area: area.to_owned(),
        created_seq: 1,
        ..node(id, Kind::Summary, Status::Current)
    };
    nodes.push(summary("s-1", "ingest"));
    nodes.push(summary("s-2", "eval/x"));
    nodes.push(Node {
        area: "ops/x".to_owned(),
        title: "Summarise ops/x".to_owned(),
        ..node("t-sum", Kind::Task, Status::Open)
    });
    let concerns = found(&survey(nodes, Vec::new()), Trouble::Behind);
    assert_eq!(
        concerns,
        [
            pair(
                "eval/x: 10 nodes newer than s-2",
                "hypha add task \"Summarise eval/x\" --area eval/x --priority 3"
            ),
            pair(
                "ingest: 10 nodes newer than s-1",
                "hypha add task \"Summarise ingest\" --area ingest --priority 3"
            ),
            pair(
                "ingest/x: 10 nodes and no summary",
                "hypha add task \"Summarise ingest/x\" --area ingest/x --priority 3"
            ),
        ]
    );
    Ok(())
}

#[test]
fn every_trouble_has_a_label_and_counts_one_and_many() {
    let labels: Vec<&str> = TROUBLES.iter().map(|trouble| trouble.label()).collect();
    assert_eq!(
        labels,
        [
            "MARKED",
            "EVIDENCE",
            "VERIFY",
            "OWN TEST",
            "CONTRADICT",
            "STALE",
            "SETTLED",
            "UNTESTED",
            "SUMMARY",
            "IDLE"
        ]
    );
    let counted: Vec<String> = TROUBLES.iter().map(|trouble| trouble.counted(1)).collect();
    assert_eq!(
        counted,
        [
            "1 node marked for review",
            "1 finding without evidence",
            "1 finding of a done task not verified",
            "1 finding verified by its author's test",
            "1 node both supported and opposed",
            "1 stale claim",
            "1 open goal with all its tasks settled",
            "1 hypothesis nothing tests",
            "1 area behind its summary",
            "1 ready task nobody took for a day",
        ]
    );
    let many: Vec<String> = TROUBLES.iter().map(|trouble| trouble.counted(2)).collect();
    assert_eq!(
        many,
        [
            "2 nodes marked for review",
            "2 findings without evidence",
            "2 findings of done tasks not verified",
            "2 findings verified by their author's test",
            "2 nodes both supported and opposed",
            "2 stale claims",
            "2 open goals with all their tasks settled",
            "2 hypotheses nothing tests",
            "2 areas behind their summary",
            "2 ready tasks nobody took for a day",
        ]
    );
}

#[test]
fn concerns_come_in_the_order_of_the_troubles() {
    let nodes = vec![
        Node {
            updated_at: NOW - IDLE_SECONDS,
            ..node("t-1", Kind::Task, Status::Open)
        },
        Node {
            review: true,
            ..node("f-1", Kind::Finding, Status::Stated)
        },
    ];
    let order: Vec<Trouble> = audit(&survey(nodes, Vec::new()))
        .iter()
        .map(|concern: &Concern| concern.trouble)
        .collect();
    assert_eq!(order, [Trouble::Marked, Trouble::Idle]);
}
