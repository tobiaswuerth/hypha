use hypha_domain::kinds::Kind;
use hypha_domain::render::tidy::{MOST_LISTED, matter};
use hypha_domain::statuses::Status;
use hypha_domain::tidy::{Behind, Marked, Mess};
use hypha_domain::values::Node;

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

#[test]
fn a_tidy_brief_lists_each_set_each_moot_task_each_loose_node_each_contradiction_each_mark_and_each_lagging_area() {
    let summary = Node::new("s-0001", Kind::Summary, "Where the parser stands");
    let found = Mess {
        duplicates: vec![vec![
            cited("f-0001", Status::Stated, "src/a.rs#L1"),
            cited("f-0002", Status::Verified, "src/b.rs#L2"),
        ]],
        moot: vec![step("t-0001", Kind::Task, Status::Open)],
        contradicted: vec![finding("f-0003", Status::Stated, "")],
        marked: vec![
            Marked {
                node: flagged("f-0004", Status::Stated),
                cause: "f-0001 was superseded by f-0002".to_owned(),
            },
            Marked {
                node: flagged("f-0005", Status::Stated),
                cause: String::new(),
            },
        ],
        behind: vec![
            Behind {
                area: "parser".to_owned(),
                summary: Some(summary),
                newer: 12,
            },
            Behind {
                area: "writer".to_owned(),
                summary: None,
                newer: 10,
            },
        ],
        loose: vec![step("g-0001", Kind::Goal, Status::Open)],
        project: None,
    };
    assert_eq!(
        matter(&found),
        "8 items to tidy\n\
         \n\
         DUPLICATES  findings of one area that say the same: merge each set into one finding\n\
         set 1\n\
         - f-0001 finding stated parser \"Tables parse\" · refs src/a.rs#L1\n\
         - f-0002 finding verified parser \"Tables parse\" · refs src/b.rs#L2\n\
         \n\
         MOOT TASKS  open tasks of a goal that is met or dropped\n\
         - t-0001 task open \"Step\"\n\
         \n\
         LOOSE  goals and tasks an agent added outside every goal of the human: put each under the goal it serves\n\
         - g-0001 goal open \"Step\"\n\
         \n\
         CONTRADICTED  current nodes that current nodes both support and oppose\n\
         - f-0003 finding stated \"Tables parse\"\n\
         \n\
         MARKED  nodes that rest on something that changed: read what it rests on, then settle the mark\n\
         - f-0004 finding stated \"Tables parse\" \u{b7} f-0001 was superseded by f-0002\n\
         - f-0005 finding stated \"Tables parse\"\n\
         \n\
         BEHIND  areas that gained nodes since their summary: write a new summary that covers them\n\
         - parser \u{b7} 12 nodes newer than s-0001 \"Where the parser stands\"\n\
         - writer \u{b7} 10 nodes and no summary\n"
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
