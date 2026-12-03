use hypha_domain::kinds::Kind;
use hypha_domain::render::delta::{Delta, LATE, MOST_DELTA, News, delta, freed, quoted, recent, took_over};
use hypha_domain::statuses::Status;
use hypha_domain::values::{Change, Claim, EVERYONE, Node, Operation};

fn news(changes: Vec<Change>, nodes: Vec<Node>) -> News {
    News {
        actor: "a".to_owned(),
        first: false,
        crowded: false,
        seen: 40,
        hints: Vec::new(),
        changes,
        nodes,
    }
}

fn change(seq: i64, actor: &str, entity: &str, operation: Operation, detail: &str) -> Change {
    Change {
        seq,
        at: 0,
        actor: actor.to_owned(),
        entity: entity.to_owned(),
        operation,
        detail: detail.to_owned(),
    }
}

fn node(id: &str, kind: Kind, author: &str, title: &str) -> Node {
    Node {
        author: author.to_owned(),
        ..Node::new(id, kind, title)
    }
}

fn hint(id: &str, to: &str) -> Node {
    Node {
        recipient: to.to_owned(),
        ..node(id, Kind::Hint, "human", "Look at the parser first")
    }
}

#[test]
fn nothing_new_says_so() {
    assert_eq!(delta(&news(Vec::new(), Vec::new())), Delta::default());
    assert_eq!(recent(&[]), "SINCE YOUR LAST CALL  nothing new\n");
    let lines = ["! one".to_owned(), "+ two".to_owned()];
    assert_eq!(
        recent(&lines),
        "SINCE YOUR LAST CALL  ! one\n                      + two\n"
    );
}

#[test]
fn a_first_call_and_a_second_process_are_told() {
    let told = delta(&News {
        first: true,
        crowded: true,
        ..news(Vec::new(), Vec::new())
    });
    assert_eq!(
        told.lines,
        [
            "first call of a: what others change from now on shows here",
            "! another process also acts as a: give each agent its own HYPHA_AGENT",
        ]
    );
}

#[test]
fn hints_come_first_and_are_shown_once_without_their_own_change() {
    let added = change(41, "human", "h-2m1q", Operation::Hint, "");
    let told = delta(&News {
        hints: vec![hint("h-2m1q", "a")],
        ..news(vec![added], vec![hint("h-2m1q", "a")])
    });
    assert_eq!(told.lines, ["! h-2m1q hint from human: \"Look at the parser first\""]);
    assert_eq!(told.shown, ["h-2m1q"]);
}

#[test]
fn a_lost_claim_names_who_took_it() {
    assert_eq!(took_over("a"), "took over from a");
    assert_eq!(freed("a"), "freed from a");
    let changes = vec![
        change(41, "c", "t-9k2q", Operation::Claim, &took_over("a")),
        change(42, "human", "t-4b1q", Operation::Release, &freed("a")),
        change(43, "c", "t-5d0q", Operation::Claim, &took_over("b")),
    ];
    let told = delta(&news(changes, Vec::new()));
    assert_eq!(
        told.lines,
        [
            "! t-9k2q was taken over by c",
            "! t-4b1q was freed by human",
            "+ 1 other change by c"
        ]
    );
}

#[test]
fn questions_to_the_agent_and_hints_to_all_are_alarms() {
    let question = Node {
        recipient: "a".to_owned(),
        ..node("q-4p1q", Kind::Question, "b", "Which parser?")
    };
    let changes = vec![
        change(41, "b", "q-4p1q", Operation::Add, ""),
        change(42, "human", "h-7x2q", Operation::Hint, ""),
        change(43, "human", "h-8y3q", Operation::Hint, ""),
    ];
    let told = delta(&news(
        changes,
        vec![question, hint("h-7x2q", EVERYONE), hint("h-8y3q", "b")],
    ));
    assert_eq!(
        told.lines,
        [
            "! q-4p1q asked of you by b: \"Which parser?\"",
            "! h-7x2q hint from human to all: \"Look at the parser first\"",
            "+ 1 other change by human",
        ]
    );
}

#[test]
fn marks_on_the_agents_own_nodes_are_alarms_with_their_detail() {
    let owned = Node {
        status: Status::Claimed,
        claim: Some(Claim {
            owner: "a".to_owned(),
            session: 0,
            lease_until: 0,
            taken_at: 0,
        }),
        ..node("t-9k2q", Kind::Task, "c", "Parse tables")
    };
    let changes = vec![
        change(41, "c", "f-31cq", Operation::Supersede, "f-7aaq takes its place"),
        change(42, "c", "t-9k2q", Operation::Review, ""),
        change(43, "c", "f-31cq", Operation::Edit, ""),
        change(44, "a", "f-31cq", Operation::Retract, "mine"),
        change(45, "d", "f-31cq", Operation::Verify, ""),
        change(46, "d", "f-31cq", Operation::Retract, "wrong table"),
        change(47, "c", "t-9k2q", Operation::Status, "claimed -> dropped"),
    ];
    let nodes = vec![node("f-31cq", Kind::Finding, "a", "Spans need lines"), owned];
    let told = delta(&news(changes, nodes));
    assert_eq!(
        told.lines,
        [
            "! f-31cq superseded by c: f-7aaq takes its place",
            "! t-9k2q marked for review by c",
            "! f-31cq verified by d",
            "! f-31cq retracted by d: wrong table",
            "! t-9k2q moved by c: claimed -> dropped",
            "+ 1 other change by c",
        ]
    );
}

#[test]
fn additions_are_counted_and_the_newest_listed() {
    let changes = vec![
        change(41, "b", "f-1aaq", Operation::Add, ""),
        change(42, "c", "t-2bbq", Operation::Add, ""),
        change(43, "c", "f-3ccq", Operation::Add, ""),
        change(44, "c", "f-gone", Operation::Add, ""),
        change(45, "b", "t-2bbq", Operation::Status, "open -> dropped"),
    ];
    let nodes = vec![
        node("f-1aaq", Kind::Finding, "b", "One"),
        node("t-2bbq", Kind::Task, "c", "Two"),
        node("f-3ccq", Kind::Finding, "c", "Three"),
    ];
    let told = delta(&news(changes, nodes));
    assert_eq!(
        told.lines,
        [
            "+ 1 task, 2 findings, 2 other changes by b, c",
            "+ f-3ccq finding stated \"Three\"",
            "+ t-2bbq task open \"Two\"",
            "+ f-1aaq finding stated \"One\"",
        ]
    );
}

#[test]
fn a_long_delta_is_cut_and_says_where_the_rest_is() {
    let hints: Vec<Node> = (0..MOST_DELTA + 2)
        .map(|place| hint(&format!("h-{place}"), "a"))
        .collect();
    let told = delta(&News {
        crowded: true,
        hints,
        ..news(vec![change(41, "b", "t-1", Operation::Edit, "")], Vec::new())
    });
    assert_eq!(told.lines.len(), MOST_DELTA + 1);
    assert_eq!(
        told.lines.last().map(String::as_str),
        Some("... and 4 more: hypha find --since 40")
    );
    assert_eq!(told.shown.len(), MOST_DELTA - 1);
    assert_eq!(told.shown.first().map(String::as_str), Some("h-0"));
}

#[test]
fn additions_past_the_budget_are_counted_in_the_pointer() {
    let ids: Vec<String> = (0..12).map(|place| format!("f-{place:04}")).collect();
    let changes = ids
        .iter()
        .zip(41..)
        .map(|(id, seq)| change(seq, "b", id, Operation::Add, ""))
        .collect();
    let nodes = ids
        .iter()
        .map(|id| node(id, Kind::Finding, "b", "Spans need lines"))
        .collect();
    let told = delta(&news(changes, nodes));
    assert_eq!(told.lines.len(), MOST_DELTA + 1);
    assert_eq!(told.lines.first().map(String::as_str), Some("+ 12 findings by b"));
    assert_eq!(
        told.lines.last().map(String::as_str),
        Some("... and 5 more: hypha find --since 40")
    );
}

#[test]
fn a_task_of_the_agent_concluded_or_checkpointed_late_by_another_is_an_alarm() {
    let held = Node {
        status: Status::Claimed,
        claim: Some(Claim {
            owner: "a".to_owned(),
            session: 0,
            lease_until: 0,
            taken_at: 0,
        }),
        ..node("t-54ad", Kind::Task, "human", "Load fonts")
    };
    let changes = vec![
        change(41, "b", "t-y8qj", Operation::Conclude, "claimed -> done"),
        change(42, "x", "t-54ad", Operation::Checkpoint, LATE),
        change(43, "x", "t-54ad", Operation::Checkpoint, ""),
        change(44, "c", "t-0thr", Operation::Conclude, "claimed -> done"),
    ];
    let nodes = vec![
        node("t-y8qj", Kind::Task, "a", "Parse tables"),
        held,
        node("t-0thr", Kind::Task, "c", "Other work"),
    ];
    let told = delta(&news(changes, nodes));
    assert_eq!(
        told.lines,
        [
            "! t-y8qj concluded by b: claimed -> done",
            "! t-54ad late checkpoint by x: hypha show t-54ad",
            "+ 2 other changes by c, x",
        ]
    );
}

#[test]
fn a_hint_with_a_body_points_to_the_rest() {
    let long = Node {
        body: "Use the streaming parser.".to_owned(),
        ..hint("h-56h7", "a")
    };
    assert_eq!(quoted(&long), "\"Look at the parser first\" (more: hypha show h-56h7)");
    assert_eq!(quoted(&hint("h-2m1q", "a")), "\"Look at the parser first\"");
    let everyone = Node {
        body: "All of it.".to_owned(),
        ..hint("h-7x2q", EVERYONE)
    };
    let told = delta(&News {
        hints: vec![long],
        ..news(vec![change(41, "human", "h-7x2q", Operation::Hint, "")], vec![everyone])
    });
    assert_eq!(
        told.lines,
        [
            "! h-56h7 hint from human: \"Look at the parser first\" (more: hypha show h-56h7)",
            "! h-7x2q hint from human to all: \"Look at the parser first\" (more: hypha show h-7x2q)",
        ]
    );
}
