use hypha_domain::ago::{HOUR, MINUTE};
use hypha_domain::audit::{Survey, audit};
use hypha_domain::health::{JOURNAL, LEAST_SQLITE, Observation};
use hypha_domain::kinds::Kind;
use hypha_domain::ranking::Candidate;
use hypha_domain::render::orient::{
    Busy, Holding, MOST_AREAS, Orientation, Progress, UNNAMED, listed, orientation, store,
};
use hypha_domain::statuses::Status;
use hypha_domain::values::{Checkpoint, Claim, Node};

const NOW: i64 = 100_000;

fn observation() -> Observation {
    Observation {
        sqlite: LEAST_SQLITE,
        journal: JOURNAL.to_owned(),
        store: "/work/project/.hypha/store.db".to_owned(),
    }
}

fn empty() -> Orientation {
    Orientation {
        project: "/work/project".to_owned(),
        actor: "human".to_owned(),
        named: false,
        holdings: Vec::new(),
        asked: Vec::new(),
        hints: Vec::new(),
        goals: Vec::new(),
        delta: None,
        others: Vec::new(),
        ready: Vec::new(),
        concerns: Vec::new(),
        nodes: Vec::new(),
        observation: observation(),
        idle: None,
        session: 0,
        now: NOW,
    }
}

fn claimed(id: &str, owner: &str, area: &str, taken_at: i64) -> Node {
    Node {
        status: Status::Claimed,
        area: area.to_owned(),
        fence: 4,
        claim: Some(Claim {
            owner: owner.to_owned(),
            session: 0,
            lease_until: NOW + 12 * MINUTE,
            taken_at,
        }),
        ..Node::new(id, Kind::Task, "Parse tables")
    }
}

fn numbered(kind: Kind, count: usize) -> Vec<Node> {
    (0..count)
        .map(|place| Node::new(&format!("{}-{place}", kind.prefix()), kind, "Step"))
        .collect()
}

fn areas(names: &[&str]) -> Vec<Node> {
    names
        .iter()
        .map(|area| Node {
            area: (*area).to_owned(),
            ..Node::new("t-1", Kind::Task, "Step")
        })
        .collect()
}

#[test]
fn an_empty_project_reads_in_five_lines_and_says_how_to_start() {
    let expected = "PROJECT    /work/project\n\
                    YOU        human, HYPHA_AGENT not set: an agent sets HYPHA_AGENT=<its name>; you set \
                    HYPHA_AGENT=human to claim\n\
                    GOAL       none open: hypha add goal \"<what success means>\" --criterion \"<how to tell>\"\n\
                    READY      none: hypha next --claim plans what comes next\n\
                    STORE      /work/project/.hypha/store.db (SQLite 3.51.3)\n";
    assert_eq!(orientation(&empty()), expected);
    let nicknamed = Orientation {
        actor: "amber-fox-7k2q".to_owned(),
        session: 9,
        ..empty()
    };
    let unnamed = format!("YOU        unnamed, acting as amber-fox-7k2q: {UNNAMED}\n");
    assert!(orientation(&nicknamed).contains(&unnamed));
}

#[test]
fn you_shows_each_claim_with_its_checkpoint_what_was_recorded_and_what_was_asked() {
    let checkpoint = Checkpoint {
        task: "t-9k2q".to_owned(),
        seq: 3,
        at: NOW - 18 * MINUTE,
        agent: "b".to_owned(),
        done: "parsed".to_owned(),
        remaining: "merge cells\nand more".to_owned(),
        decisions: String::new(),
        uncertain: "spans".to_owned(),
        late: false,
    };
    let mut recorded = numbered(Kind::Finding, 3);
    recorded.extend(numbered(Kind::Task, 1));
    let view = Orientation {
        actor: "b".to_owned(),
        named: true,
        holdings: vec![Holding {
            task: claimed("t-9k2q", "b", "", NOW - 40 * MINUTE),
            checkpoint: Some(checkpoint),
            recorded,
        }],
        asked: vec![Node::new("q-4p1q", Kind::Question, "Which parser?")],
        delta: Some(Vec::new()),
        ..empty()
    };
    let text = orientation(&view);
    let expected = "YOU        agent b\n\
                    \x20          holding t-9k2q \"Parse tables\" · claimed 40 min ago · 12 min left · fence 4\n\
                    \x20          last checkpoint 18 min ago · done: parsed · remaining: merge cells… (hypha show t-9k2q) · \
                    uncertain: spans\n\
                    \x20          recorded during t-9k2q: 1 task, 3 findings (hypha show t-9k2q)\n\
                    \x20          asked of you: q-4p1q \"Which parser?\"\n";
    assert!(text.contains(expected), "{text}");
    assert!(text.contains("SINCE YOUR LAST CALL  nothing new\n"), "{text}");
}

#[test]
fn a_claim_without_a_checkpoint_or_records_takes_one_line() {
    let view = Orientation {
        holdings: vec![Holding {
            task: Node {
                fence: 1,
                ..Node::new("t-1", Kind::Task, "Lost")
            },
            checkpoint: None,
            recorded: Vec::new(),
        }],
        ..empty()
    };
    assert!(
        orientation(&view)
            .contains("you set HYPHA_AGENT=human to claim\n           holding t-1 \"Lost\" · fence 1\nGOAL")
    );
}

#[test]
fn hints_listed_to_the_agent_are_its_own_among_the_newest_shown_and_point_to_their_body() {
    let hints = [
        (5, "h-old", "a"),
        (6, "h-all", "all"),
        (7, "h-mid", "a"),
        (8, "h-new", "a"),
        (9, "h-top", "all"),
    ]
    .map(|(seq, id, to)| Node {
        created_seq: seq,
        author: "human".to_owned(),
        recipient: to.to_owned(),
        ..Node::new(id, Kind::Hint, "Look")
    });
    let shown: Vec<&str> = listed(&hints, "a").iter().map(|hint| hint.id.as_str()).collect();
    assert_eq!(shown, ["h-new", "h-mid"]);
    let long = hints.map(|hint| Node {
        body: "Use the streaming parser.".to_owned(),
        ..hint
    });
    let view = Orientation {
        hints: long.into_iter().take(1).collect(),
        ..empty()
    };
    let text = orientation(&view);
    assert!(
        text.contains("HINTS      h-old from human: \"Look\" (more: hypha show h-old)\n"),
        "{text}"
    );
}

#[test]
fn hints_read_newest_first_and_goals_by_priority() {
    let hints = [(5, "h-old"), (9, "h-new")].map(|(seq, id)| Node {
        created_seq: seq,
        author: "human".to_owned(),
        ..Node::new(id, Kind::Hint, "Look")
    });
    let urgent = Progress {
        goal: Node {
            priority: 1,
            ..Node::new("g-2", Kind::Goal, "Ship")
        },
        tasks: Vec::new(),
    };
    let mut tasks = numbered(Kind::Task, 2);
    if let Some(task) = tasks.first_mut() {
        task.status = Status::Done;
    }
    let measured = Progress {
        goal: Node {
            criterion: "all tables load".to_owned(),
            ..Node::new("g-1", Kind::Goal, "Tables reach the warehouse")
        },
        tasks,
    };
    let view = Orientation {
        hints: hints.to_vec(),
        goals: vec![measured, urgent],
        ..empty()
    };
    let text = orientation(&view);
    assert!(
        text.contains("HINTS      h-new from human: \"Look\" | h-old from human: \"Look\"\n"),
        "{text}"
    );
    let goals = "GOAL       g-2 open \"Ship\" · no tasks yet: hypha add task \"<title>\" --parent g-2 --criterion \
                 \"<how to tell>\"\n           \
                 g-1 open \"Tables reach the warehouse\" · when: all tables load · 1 of 2 tasks settled\n";
    assert!(text.contains(goals), "{text}");
}

#[test]
fn others_ready_and_attention_name_who_works_where() {
    let active = Busy {
        task: claimed("t-4b1q", "a", "ingest/pdf", NOW - 2 * HOUR),
        checkpoint: Some(NOW - 10 * MINUTE),
    };
    let stale = Busy {
        task: claimed("t-5d0q", "c", "", NOW - 3 * HOUR),
        checkpoint: None,
    };
    let candidate = Candidate {
        task: Node {
            priority: 1,
            created_at: NOW,
            ..Node::new("t-7e2q", Kind::Task, "Merge cells")
        },
        unblocks: 3,
        neighbours: Vec::new(),
    };
    let review = Node {
        review: true,
        refs: vec!["src/a.rs#L1".to_owned()],
        ..Node::new("f-1", Kind::Finding, "Old")
    };
    let survey = Survey {
        nodes: vec![review.clone(), stale.task.clone()],
        actor: "human".to_owned(),
        now: NOW,
        ..Survey::default()
    };
    let view = Orientation {
        others: vec![active, stale],
        ready: vec![candidate],
        concerns: audit(&survey),
        nodes: vec![review],
        ..empty()
    };
    let text = orientation(&view);
    let others = "OTHERS     a on t-4b1q ingest/pdf · checkpoint 10 min ago | c on t-5d0q · claimed 3 h ago\n";
    assert!(text.contains(others), "{text}");
    assert!(
        text.contains("READY      t-7e2q p1 · unblocks 3 \"Merge cells\"\n"),
        "{text}"
    );
    let attention = "ATTENTION  1 node marked for review · 1 stale claim (c on t-5d0q, no checkpoint for 3 h) · 1 claim \
                     held over 2 h: hypha review lists them\n";
    assert!(text.contains(attention), "{text}");
}

#[test]
fn the_map_counts_each_area_with_the_areas_below_and_its_summary() {
    let mut nodes = areas(&["ingest/pdf", "eval"]);
    nodes.push(Node {
        area: "ingest/pdf".to_owned(),
        created_seq: 2,
        ..Node::new("s-4kxq", Kind::Summary, "Where pdf stands")
    });
    nodes.push(Node {
        area: "ingest/pdf/cells".to_owned(),
        created_seq: 3,
        ..Node::new("t-2", Kind::Task, "Later")
    });
    let view = Orientation { nodes, ..empty() };
    let text = orientation(&view);
    assert!(
        text.contains("MAP        eval 1 · ingest 3 · ingest/pdf 3 s-4kxq (1 behind) · ingest/pdf/cells 1\n"),
        "{text}"
    );
}

#[test]
fn long_lists_are_cut_and_name_the_call_that_shows_the_rest() {
    let holdings = (0..4)
        .map(|place| Holding {
            task: claimed(&format!("t-{place}"), "b", "", NOW),
            checkpoint: None,
            recorded: Vec::new(),
        })
        .collect();
    let goals = numbered(Kind::Goal, 4)
        .into_iter()
        .map(|goal| Progress {
            goal,
            tasks: Vec::new(),
        })
        .collect();
    let others = (0..6)
        .map(|place| Busy {
            task: claimed(&format!("t-{place}"), "a", "", NOW),
            checkpoint: None,
        })
        .collect();
    let ready = numbered(Kind::Task, 6)
        .into_iter()
        .map(|task| Candidate {
            task,
            unblocks: 0,
            neighbours: Vec::new(),
        })
        .collect();
    let names: Vec<String> = (0..=MOST_AREAS).map(|place| format!("area{place:02}")).collect();
    let view = Orientation {
        actor: "b".to_owned(),
        holdings,
        asked: numbered(Kind::Question, 4),
        hints: numbered(Kind::Hint, 4),
        goals,
        others,
        ready,
        nodes: areas(&names.iter().map(String::as_str).collect::<Vec<&str>>()),
        ..empty()
    };
    let text = orientation(&view);
    for call in [
        "1 more: hypha find --owner b --status claimed\n",
        "1 more: hypha find --kind question --status open --to b\n",
        " | 1 more: hypha find --kind hint --status active\n",
        "1 more: hypha find --kind goal --status open\n",
        " | 1 more: hypha find --status claimed\n",
        " | 1 more: hypha next --count 6\n",
        " · 1 more area\n",
    ] {
        assert!(text.contains(call), "{call} in {text}");
    }
}

#[test]
fn the_store_lists_its_concerns() {
    let troubled = Observation {
        sqlite: LEAST_SQLITE - 1,
        ..observation()
    };
    let text = store(&troubled);
    assert!(
        text.starts_with(
            "STORE      /work/project/.hypha/store.db (SQLite 3.51.2)\n           ! SQLite 3.51.2 is older"
        )
    );
}
