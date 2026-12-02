use hypha_domain::ago::{HOUR, MINUTE};
use hypha_domain::audit::OWN_TEST;
use hypha_domain::kinds::{KINDS, Kind};
use hypha_domain::relations::Relation;
use hypha_domain::render::show::{MOST_LINKS, Origin, Shown, content, criterion, show, unproven};
use hypha_domain::statuses::Status;
use hypha_domain::values::{Change, Checkpoint, Claim, Link, Node, Operation};

const NOW: i64 = 50_000;

fn shown(node: Node) -> Shown {
    Shown {
        node,
        links: Vec::new(),
        history: Vec::new(),
        checkpoints: Vec::new(),
        provenance: None,
        now: NOW,
    }
}

fn change(entity: &str, actor: &str, operation: Operation, detail: &str) -> Change {
    Change {
        seq: 1,
        at: NOW - 3 * MINUTE,
        actor: actor.to_owned(),
        entity: entity.to_owned(),
        operation,
        detail: detail.to_owned(),
    }
}

fn checkpoint(agent: &str, at: i64, done: &str, late: bool) -> Checkpoint {
    Checkpoint {
        task: "t-9k2".to_owned(),
        seq: 1,
        at,
        agent: agent.to_owned(),
        done: done.to_owned(),
        remaining: "the footers\nand more".to_owned(),
        decisions: String::new(),
        uncertain: String::new(),
        late,
    }
}

fn origin(id: &str, refs: &[&str], sources: Vec<Origin>) -> Origin {
    let node = Node {
        refs: refs.iter().map(|&reference| reference.to_owned()).collect(),
        ..Node::new(id, Kind::Finding, "A finding")
    };
    Origin {
        node,
        sources,
        hidden: 0,
        deeper: false,
        repeat: false,
    }
}

#[test]
fn a_claimed_task_shows_its_fields_claim_criterion_body_and_checkpoints() {
    let task = Node {
        status: Status::Claimed,
        area: "ingest/pdf".to_owned(),
        tags: vec!["pdf".to_owned(), "tables".to_owned()],
        criterion: "every fixture parses".to_owned(),
        body: "Start with the header.\nThen the rows.".to_owned(),
        author: "a".to_owned(),
        created_at: NOW - 2 * HOUR,
        version: 4,
        priority: 1,
        fence: 3,
        claim: Some(Claim {
            owner: "b".to_owned(),
            session: 7,
            lease_until: NOW + 12 * MINUTE,
            taken_at: NOW - 40 * MINUTE,
        }),
        ..Node::new("t-9k2", Kind::Task, "Parse tables")
    };
    let view = Shown {
        checkpoints: vec![
            checkpoint("c", NOW - 3 * MINUTE, "kept the header", true),
            checkpoint("b", NOW - 18 * MINUTE, "parsed the header", false),
        ],
        ..shown(task)
    };
    assert_eq!(
        show(&view),
        "t-9k2 task claimed v4 p1 \"Parse tables\"\n\
         area       ingest/pdf\n\
         tags       pdf, tables\n\
         by         a · 2 h ago\n\
         claimed    by b · 12 min left · fence 3\n\
         done when  every fixture parses\n\
         body       Start with the header.\n\
         \x20          Then the rows.\n\
         checkpoint  18 min ago by b\n\
         \x20           done       parsed the header\n\
         \x20           remaining  the footers\n\
         \x20                      and more\n\
         late       3 min ago by c\n\
         \x20          done       kept the header\n\
         \x20          remaining  the footers\n\
         \x20                     and more\n"
    );
}

#[test]
fn links_are_grouped_out_and_in_by_relation_and_cut_at_the_budget() {
    let goal = Node::new("g-1a2", Kind::Goal, "Tables reach the warehouse");
    let mut links = vec![(Link::new("t-9k2", Relation::PartOf, "g-1a2"), goal)];
    for place in 0..=MOST_LINKS {
        let id = format!("f-{place}");
        let finding = Node::new(&id, Kind::Finding, "A finding");
        links.push((Link::new(&id, Relation::DerivedFrom, "t-9k2"), finding));
    }
    let hint = Node::new("h-2m1", Kind::Hint, "Look here");
    let on = Link {
        label: "on".to_owned(),
        ..Link::new("h-2m1", Relation::Relates, "t-9k2")
    };
    links.push((on, hint));
    let view = Shown {
        links,
        ..shown(Node::new("t-9k2", Kind::Task, "Parse tables"))
    };
    let text = show(&view);
    let (_, listed) = text.split_once("links out").unwrap_or_default();
    let rows: Vec<&str> = listed.lines().map(str::trim).collect();
    assert_eq!(
        rows.first(),
        Some(&"part_of g-1a2 goal open \"Tables reach the warehouse\"")
    );
    assert_eq!(
        rows.get(1),
        Some(&"links in   derived_from f-0 finding stated \"A finding\"")
    );
    assert_eq!(
        rows.get(MOST_LINKS + 1),
        Some(&"1 more: hypha find --linked t-9k2 --relation derived_from")
    );
    assert_eq!(rows.last(), Some(&"relates (on) h-2m1 hint active \"Look here\""));
}

#[test]
fn a_flagged_node_names_the_cause_of_its_review_or_only_the_fix() {
    let task = Node {
        review: true,
        ..Node::new("t-9k2", Kind::Task, "Parse tables")
    };
    let cause = change("t-9k2", "c", Operation::Review, "f-31c was superseded by f-7aa");
    let view = Shown {
        history: vec![cause],
        ..shown(task.clone())
    };
    assert!(
        show(&view)
            .contains("\nreview     f-31c was superseded by f-7aa: check it, then hypha update t-9k2 --reviewed\n")
    );
    assert!(show(&shown(task)).contains("\nreview     check it, then hypha update t-9k2 --reviewed\n"));
}

#[test]
fn a_verified_finding_says_who_verified_it_and_by_which_test() {
    let verified = Node {
        status: Status::Verified,
        refs: vec!["src/a.rs#L10-20".to_owned(), "test:parse_spans".to_owned()],
        ..Node::new("f-31c", Kind::Finding, "Spans need ruling lines")
    };
    let own = format!("{OWN_TEST} parse_spans");
    let cases = [
        ("", "verified   by b\n".to_owned()),
        ("test parse_spans", "verified   by b, test parse_spans\n".to_owned()),
        (own.as_str(), format!("verified   by {own}\n")),
        (
            "own check parse_spans",
            "verified   by b, own check parse_spans\n".to_owned(),
        ),
    ];
    for (detail, expected) in cases {
        let view = Shown {
            history: vec![change("f-31c", "b", Operation::Verify, detail)],
            ..shown(verified.clone())
        };
        assert!(show(&view).contains(&expected), "{detail}");
    }
    let text = show(&shown(verified));
    assert!(!text.contains("verified  "));
    assert!(text.contains("refs       src/a.rs#L10-20\n           test:parse_spans\n"));
}

#[test]
fn a_retracted_finding_gives_the_reason_and_asks_for_no_evidence() {
    let retracted = Node {
        status: Status::Retracted,
        ..Node::new("f-31c", Kind::Finding, "Spans need ruling lines")
    };
    let reason = change(
        "f-31c",
        "a",
        Operation::Retract,
        "stated -> retracted: the sample was wrong",
    );
    let view = Shown {
        history: vec![reason],
        ..shown(retracted.clone())
    };
    let text = show(&view);
    assert!(text.contains("\nretracted  by a 3 min ago: the sample was wrong\n"));
    assert!(!text.contains("refs"));
    assert!(!show(&shown(retracted)).contains("retracted  by"));
}

#[test]
fn a_moved_node_gives_the_reason_of_the_move_that_brought_it_to_its_status() {
    let hypothesis = Node {
        status: Status::Supported,
        ..Node::new("hy-8t0", Kind::Hypothesis, "Round trips keep the data")
    };
    let supported = change(
        "hy-8t0",
        "b",
        Operation::Status,
        "open -> supported: the round-trip test passed",
    );
    let view = Shown {
        history: vec![supported, change("hy-8t0", "c", Operation::Link, "relates t-1")],
        ..shown(hypothesis)
    };
    assert!(show(&view).contains("\nsupported  by b 3 min ago: the round-trip test passed\n"));
    let goal = Node {
        status: Status::Met,
        ..Node::new("g-1a2", Kind::Goal, "Tables load")
    };
    let silent = Shown {
        history: vec![change("g-1a2", "human", Operation::Status, "open -> met")],
        ..shown(goal)
    };
    assert!(!show(&silent).contains("\nmet "));
}

#[test]
fn a_reason_given_for_an_earlier_status_is_not_shown_for_the_current_one() {
    let freed = change(
        "t-9k2",
        "b",
        Operation::Status,
        "claimed -> open: the parser is missing",
    );
    let released = change("t-9k2", "c", Operation::Release, "claimed -> open");
    let open = Node::new("t-9k2", Kind::Task, "Parse tables");
    let view = Shown {
        history: vec![freed.clone(), change("t-9k2", "c", Operation::Claim, ""), released],
        ..shown(open.clone())
    };
    assert!(!show(&view).contains("the parser is missing"));
    let claimed = Node {
        status: Status::Claimed,
        ..open.clone()
    };
    let again = Shown {
        history: vec![freed.clone(), change("t-9k2", "c", Operation::Claim, "")],
        ..shown(claimed)
    };
    assert!(!show(&again).contains("the parser is missing"));
    let reopened = Shown {
        history: vec![freed],
        ..shown(open)
    };
    assert!(show(&reopened).contains("\nopen       by b 3 min ago: the parser is missing\n"));
}

#[test]
fn a_finding_without_evidence_says_how_to_add_it_unless_it_derives_from_a_finding() {
    let bare = Node::new("f-7aa", Kind::Finding, "Spans need lines");
    assert!(show(&shown(bare.clone())).contains(&format!("\nrefs       {}\n", unproven("f-7aa"))));
    let source = Node::new("f-31c", Kind::Finding, "Spans need ruling lines");
    let view = Shown {
        links: vec![(Link::new("f-7aa", Relation::DerivedFrom, "f-31c"), source)],
        ..shown(bare)
    };
    assert!(!show(&view).contains("refs"));
    assert_eq!(
        unproven("f-7aa"),
        "no evidence yet: add it with hypha update f-7aa --refs <file#L10-20>"
    );
}

#[test]
fn each_kind_names_its_criterion_and_a_recipient_shows() {
    let labels = KINDS.map(criterion);
    assert_eq!(
        labels,
        [
            "when",
            "done when",
            "criterion",
            "test",
            "criterion",
            "criterion",
            "criterion",
            "criterion"
        ]
    );
    let question = Node {
        recipient: "human".to_owned(),
        ..Node::new("q-4p1", Kind::Question, "Which parser?")
    };
    assert!(show(&shown(question)).contains("\nto         human\n"));
}

#[test]
fn the_content_of_a_node_is_its_header_criterion_and_body() {
    let hypothesis = Node {
        criterion: "a sample of 20 parses".to_owned(),
        body: "Ruling lines mark spans.".to_owned(),
        ..Node::new("hy-1", Kind::Hypothesis, "Lines mark spans")
    };
    assert_eq!(
        content(&hypothesis),
        "hy-1 hypothesis open v1 p2 \"Lines mark spans\"\ntest       a sample of 20 parses\nbody       Ruling \
         lines mark spans."
    );
    let bare = Node::new("t-1", Kind::Task, "Parse");
    assert_eq!(content(&bare), "t-1 task open v1 p2 \"Parse\"");
}

#[test]
fn provenance_traces_sources_with_refs_and_says_what_it_left_out() {
    let deep = Origin {
        deeper: true,
        ..origin("f-4", &[], Vec::new())
    };
    let seen = Origin {
        repeat: true,
        ..origin("f-1", &["a.rs#L1"], Vec::new())
    };
    let middle = Origin {
        hidden: 2,
        ..origin("t-2", &[], vec![deep, seen])
    };
    let root = origin(
        "f-9",
        &[],
        vec![origin("f-1", &["a.rs#L1", "b.rs"], Vec::new()), middle],
    );
    let view = Shown {
        provenance: Some(root),
        ..shown(Node::new("f-9", Kind::Finding, "A finding"))
    };
    let text = show(&view);
    let (_, traced) = text.split_once("sources    ").unwrap_or_default();
    assert_eq!(
        traced,
        "f-1 finding stated \"A finding\" · refs a.rs#L1, b.rs\n\
         \x20          t-2 finding stated \"A finding\"\n\
         \x20            f-4 finding stated \"A finding\"\n\
         \x20              deeper: hypha show f-4 --provenance\n\
         \x20            f-1 finding stated \"A finding\" · refs a.rs#L1 (see above)\n\
         \x20            2 more: hypha find --linked t-2 --relation derived_from\n"
    );
}

#[test]
fn a_node_without_sources_says_so_under_sources() {
    let view = Shown {
        provenance: Some(origin("f-9", &[], Vec::new())),
        ..shown(Node::new("f-9", Kind::Finding, "A finding"))
    };
    assert!(show(&view).ends_with("\nsources    none: f-9 derives from no node\n"));
}
