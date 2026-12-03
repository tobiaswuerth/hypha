use hypha_domain::ago::MINUTE;
use hypha_domain::kinds::Kind;
use hypha_domain::relations::Relation;
use hypha_domain::render::delta::MOST_DELTA;
use hypha_domain::render::found::{Hit, MOST_FOUND, MOST_LIMIT, Matches, NOTHING_FOUND, PARTIAL, found, limited};
use hypha_domain::render::orient::MOST_AREAS;
use hypha_domain::render::outcomes::{
    Outcome, answered, answered_by, claimed, derives, flagged, freed_from, kept, linked, marked, new_area, no_area,
    no_goal, outcome, reopened, split, superseded, takes_place, two_tasks, unanswered, was_retracted, was_superseded,
};
use hypha_domain::statuses::Status;
use hypha_domain::values::{Claim, Node};

const NOW: i64 = 50_000;

fn strings(items: &[&str]) -> Vec<String> {
    items.iter().map(|&item| item.to_owned()).collect()
}

fn hit(node: Node) -> Hit {
    Hit {
        node,
        checkpoint: None,
        sources: Vec::new(),
    }
}

#[test]
fn an_outcome_starts_with_the_result_and_lists_links_effects_similar_and_warnings() {
    let finding = Node {
        area: "ingest".to_owned(),
        ..Node::new("f-7aa", Kind::Finding, "Spans need lines")
    };
    let answer = Outcome {
        notes: strings(&["from your claim t-9k2: derived_from t-9k2"]),
        links: strings(&["derived_from t-9k2", "supersedes f-31c"]),
        effects: strings(&["f-31c superseded by f-7aa"]),
        similar: vec![Node::new("f-1", Kind::Finding, "Spans need ruling lines")],
        warnings: strings(&["no area: hypha update f-7aa --area <area> puts it on the map"]),
        ..Outcome::new("added", finding)
    };
    assert_eq!(
        outcome(&answer),
        "added f-7aa finding stated v1 p2 \"Spans need lines\"\n\
         from your claim t-9k2: derived_from t-9k2\n\
         linked     derived_from t-9k2\n\
         \x20          supersedes f-31c\n\
         effects    f-31c superseded by f-7aa\n\
         similar    f-1 finding stated \"Spans need ruling lines\"\n\
         ! no area: hypha update f-7aa --area <area> puts it on the map\n"
    );
    let bare = Outcome::new("sent", Node::new("h-2m1", Kind::Hint, "Look here"));
    assert_eq!(outcome(&bare), "sent h-2m1 hint active v1 p2 \"Look here\"\n");
}

#[test]
fn the_texts_of_links_and_their_effects_name_both_ends() {
    assert_eq!(linked(Relation::Answers, "q-4p1", ""), "answers q-4p1");
    assert_eq!(linked(Relation::Relates, "t-9k2", "on"), "relates t-9k2 (on)");
    assert_eq!(takes_place("f-7aa"), "f-7aa takes its place");
    assert_eq!(superseded("f-31c", "f-7aa"), "f-31c superseded by f-7aa");
    assert_eq!(was_superseded("f-31c", "f-7aa"), "f-31c was superseded by f-7aa");
    assert_eq!(
        was_retracted("f-31c", "wrong sample"),
        "f-31c was retracted: wrong sample"
    );
    assert_eq!(
        flagged("f-9", "derives from f-31c"),
        "f-9 marked for review: derives from f-31c"
    );
    assert_eq!(answered_by("f-2k8"), "open -> answered: f-2k8 answers it");
    assert_eq!(answered("q-4p1"), "q-4p1 answered");
    assert_eq!(unanswered(), "answered -> open: no answer left");
    assert_eq!(reopened("q-4p1"), "q-4p1 open again: no answer left");
    assert_eq!(freed_from("t-9k2", "b"), "freed t-9k2 from b");
    let dropped = Node {
        status: Status::Dropped,
        ..Node::new("q-4p1", Kind::Question, "Which parser?")
    };
    assert_eq!(kept(&dropped), "q-4p1 stays dropped");
}

#[test]
fn review_marks_name_the_nodes_and_their_cause() {
    assert_eq!(
        marked(&strings(&["f-9", "t-1"]), "f-31c was superseded by f-7aa"),
        Some("marked for review: f-9, t-1 (f-31c was superseded by f-7aa)".to_owned())
    );
    assert_eq!(marked(&[], "f-31c was superseded by f-7aa"), None);
    let retracted = Node {
        status: Status::Retracted,
        ..Node::new("f-31c", Kind::Finding, "Spans")
    };
    assert_eq!(derives(&retracted, None), "derives from f-31c, which is retracted");
    assert_eq!(
        derives(&retracted, Some("f-7aa")),
        "derives from f-31c, superseded by f-7aa: derive from f-7aa instead"
    );
}

#[test]
fn what_a_claim_supplied_is_said() {
    let task = Node {
        area: "ingest".to_owned(),
        ..Node::new("t-9k2", Kind::Task, "Parse tables")
    };
    assert_eq!(
        claimed(&task, true, true),
        Some("from your claim t-9k2: derived_from t-9k2, area ingest".to_owned())
    );
    assert_eq!(
        claimed(&task, false, true),
        Some("from your claim t-9k2: area ingest".to_owned())
    );
    assert_eq!(claimed(&task, false, false), None);
    let bare = Node::new("t-tpx", Kind::Task, "Parse tables");
    assert_eq!(
        claimed(&bare, true, true),
        Some("from your claim t-tpx: derived_from t-tpx".to_owned())
    );
    assert_eq!(claimed(&bare, false, true), None);
}

#[test]
fn review_marks_past_the_budget_point_to_review() {
    let ids: Vec<String> = (0..=MOST_DELTA).map(|place| format!("f-{place}")).collect();
    let kept: Vec<String> = ids.iter().take(MOST_DELTA).cloned().collect();
    assert_eq!(
        marked(&ids, "f-31c was retracted: wrong sample"),
        Some(format!(
            "marked for review: {}, 1 more: hypha review (f-31c was retracted: wrong sample)",
            kept.join(", ")
        ))
    );
}

#[test]
fn a_new_area_lists_the_others_up_to_the_budget() {
    assert_eq!(
        new_area("f-7aa", "ingest/xls", &strings(&["eval", "ingest/pdf"])),
        "new area ingest/xls, beside eval, ingest/pdf: if you meant one of those, hypha update f-7aa --area <area>"
    );
    let many: Vec<String> = (0..=MOST_AREAS).map(|place| format!("a{place}")).collect();
    assert!(new_area("f-7aa", "b", &many).contains(", a11, 1 more area: if you meant"));
    assert_eq!(
        no_area("f-7aa"),
        "no area: hypha update f-7aa --area <area> puts it on the map"
    );
}

#[test]
fn a_task_is_told_to_split_to_join_a_goal_or_to_be_cut_into_parts() {
    assert_eq!(
        split("t-7aa"),
        "t-7aa waits on its parts now: hypha conclude --release hands it back, then hypha next --claim takes a part"
    );
    assert_eq!(
        no_goal("t-7aa"),
        "serves no goal: hypha update t-7aa --link part_of:<goal or task> puts it under one"
    );
    assert_eq!(
        two_tasks("t-7aa", "and"),
        "may hold more than one task (\"and\"): if so, split it into parts with hypha add task \"<part>\" --parent \
         t-7aa --criterion \"<how to tell>\""
    );
}

#[test]
fn found_nodes_read_one_per_line_with_their_markers() {
    let task = Node {
        status: Status::Claimed,
        claim: Some(Claim {
            owner: "b".to_owned(),
            session: 0,
            lease_until: NOW + 12 * MINUTE,
            taken_at: NOW - 40 * MINUTE,
        }),
        ..Node::new("t-9k2", Kind::Task, "Parse tables")
    };
    let claimed = Hit {
        checkpoint: Some(NOW - 10 * MINUTE),
        ..hit(task)
    };
    let bare = hit(Node::new("f-7aa", Kind::Finding, "Spans need lines"));
    let derived = Hit {
        sources: vec![Kind::Finding],
        ..hit(Node::new("f-8bb", Kind::Finding, "Spans need rulers"))
    };
    let matches = Matches {
        hits: vec![claimed, bare, derived],
        total: 3,
        partial: false,
        now: NOW,
    };
    assert_eq!(
        found(&matches),
        "found 3 nodes\n\
         t-9k2 task claimed \"Parse tables\" [claimed by b, 12 min left] [checkpoint 10 min ago]\n\
         f-7aa finding stated \"Spans need lines\" [no evidence]\n\
         f-8bb finding stated \"Spans need rulers\"\n"
    );
}

#[test]
fn a_partial_empty_or_cut_find_says_so() {
    let goal = hit(Node::new("g-1", Kind::Goal, "Tables load"));
    let partial = Matches {
        hits: vec![goal.clone()],
        total: 1,
        partial: true,
        now: NOW,
    };
    assert_eq!(found(&partial), format!("{PARTIAL}\ng-1 goal open \"Tables load\"\n"));
    let none = Matches {
        hits: Vec::new(),
        total: 0,
        partial: false,
        now: NOW,
    };
    assert_eq!(found(&none), format!("{NOTHING_FOUND}\n"));
    let cut = Matches {
        total: 25,
        partial: false,
        ..partial
    };
    assert_eq!(
        found(&cut),
        "found 25 nodes\ng-1 goal open \"Tables load\"\n24 more: find again with --limit up to 100, or with more \
         filters\n"
    );
}

#[test]
fn the_limit_defaults_and_stays_within_its_bounds() {
    assert_eq!(limited(None), MOST_FOUND);
    assert_eq!(limited(Some(7)), 7);
    assert_eq!(limited(Some(0)), 1);
    assert_eq!(limited(Some(1_000)), MOST_LIMIT);
}
