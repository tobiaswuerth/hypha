use std::error::Error;

use hypha_domain::audit::{Survey, Trouble, audit};
use hypha_domain::kinds::Kind;
use hypha_domain::statuses::Status;
use hypha_domain::summaries::{lag, lagging, summarising};

const BEHIND_NODES: usize = 10;
use hypha_domain::values::Node;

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

fn behind(nodes: Vec<Node>) -> Vec<(String, String)> {
    let survey = Survey {
        nodes,
        actor: "a".to_owned(),
        now: NOW,
        ..Survey::default()
    };
    audit(&survey)
        .into_iter()
        .filter(|concern| concern.trouble == Trouble::Behind)
        .map(|concern| (concern.subject, concern.command))
        .collect()
}

fn pair(subject: &str, command: &str) -> (String, String) {
    (subject.to_owned(), command.to_owned())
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
    let concerns = behind(nodes);
    assert_eq!(
        concerns,
        [
            pair(
                "eval/x: 10 nodes newer than s-2",
                "hypha add task \"Summarise eval/x\" --criterion \"a current summary covers eval/x\" --area eval/x \
                 --priority 3"
            ),
            pair(
                "ingest: 10 nodes newer than s-1",
                "hypha add task \"Summarise ingest\" --criterion \"a current summary covers ingest\" --area ingest \
                 --priority 3"
            ),
            pair(
                "ingest/x: 10 nodes and no summary",
                "hypha add task \"Summarise ingest/x\" --criterion \"a current summary covers ingest/x\" --area \
                 ingest/x --priority 3"
            ),
        ]
    );
    Ok(())
}

#[test]
fn an_area_far_behind_its_summary_and_without_a_summarising_task_needs_one() {
    let placed = |id: &str, area: &str| Node {
        area: area.to_owned(),
        created_seq: id.len().try_into().unwrap_or_default(),
        ..node(id, Kind::Finding, Status::Stated)
    };
    let mut nodes: Vec<Node> = (0..BEHIND_NODES)
        .map(|at| placed(&format!("f-e{at}"), "eval"))
        .collect();
    nodes.push(placed("f-x1", "load"));
    assert_eq!(lagging(&nodes, BEHIND_NODES), ["eval"]);
    assert_eq!(
        lagging(&nodes, BEHIND_NODES + 1),
        Vec::<String>::new(),
        "the policy waits for one more"
    );
    let task = summarising("eval");
    assert_eq!(
        (
            task.kind,
            task.title.as_str(),
            task.criterion.as_str(),
            task.area.as_str(),
            task.priority
        ),
        (Kind::Task, "Summarise eval", "a current summary covers eval", "eval", 3)
    );
    nodes.push(Node {
        status: Status::Open,
        ..task
    });
    assert_eq!(
        lagging(&nodes, BEHIND_NODES),
        Vec::<String>::new(),
        "a summarising task is open"
    );
}
