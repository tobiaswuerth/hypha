use hypha_domain::ago::MINUTE;
use hypha_domain::kinds::Kind;
use hypha_domain::render::delta::MOST_DELTA;
use hypha_domain::render::work::{Conclusion, conclusion, saved};
use hypha_domain::statuses::Status;
use hypha_domain::values::{Claim, Node};
use hypha_domain::work::Ending;

const NOW: i64 = 100_000;

fn node(id: &str, kind: Kind, status: Status, title: &str) -> Node {
    Node {
        status,
        ..Node::new(id, kind, title)
    }
}

#[test]
fn a_checkpoint_answer_counts_it_and_says_how_long_the_lease_lasts() {
    let held = Node {
        claim: Some(Claim {
            owner: "a".to_owned(),
            session: 0,
            lease_until: NOW + 15 * MINUTE,
            taken_at: NOW,
        }),
        ..node("t-9k2", Kind::Task, Status::Claimed, "Parse")
    };
    assert_eq!(
        saved(&held, 3, NOW),
        "saved checkpoint 3 of t-9k2 · lease 15 min left\n"
    );
    let ended = node("t-9k2", Kind::Task, Status::Done, "Parse");
    assert_eq!(saved(&ended, 1, NOW), "saved checkpoint 1 of t-9k2\n");
}

#[test]
fn a_conclusion_lists_its_findings_what_became_ready_the_hypotheses_and_goals_and_warns() {
    let answer = Conclusion {
        ending: Ending::Done,
        task: Node {
            version: 4,
            ..node("t-9k2", Kind::Task, Status::Done, "Parse tables")
        },
        checkpoint: Some(2),
        findings: vec![node("f-1", Kind::Finding, Status::Stated, "Tables need ruling lines")],
        unproven: vec!["f-1".to_owned()],
        ready: vec![node("t-5", Kind::Task, Status::Open, "Merge cells")],
        tests: vec![node("hy-1", Kind::Hypothesis, Status::Open, "Lines mark spans")],
        goals: vec![node("g-1", Kind::Goal, Status::Open, "Tables load")],
        now: NOW,
    };
    let expected = "concluded t-9k2 task done v4 p2 \"Parse tables\"\n\
                    saved checkpoint 2 of t-9k2\n\
                    findings   f-1 finding stated \"Tables need ruling lines\"\n\
                    ready now  t-5 task open \"Merge cells\"\n\
                    tests      hy-1 hypothesis open \"Lines mark spans\": hypha update hy-1 --status supported, or \
                    refuted\n\
                    goals      g-1 goal open \"Tables load\": all its tasks are settled; check its criterion, then \
                    hypha update g-1 --status met\n\
                    ! no evidence yet: add it with hypha update f-1 --refs <file#L10-20>\n";
    assert_eq!(conclusion(&answer), expected);
}

#[test]
fn long_lists_of_a_conclusion_are_cut_and_name_the_call_that_shows_the_rest() {
    let many = |kind: Kind| -> Vec<Node> {
        (0..=MOST_DELTA)
            .map(|place| node(&format!("{}-{place}", kind.prefix()), kind, Status::Open, "Step"))
            .collect()
    };
    let answer = Conclusion {
        ending: Ending::Done,
        task: node("t-9k2", Kind::Task, Status::Done, "Parse tables"),
        checkpoint: None,
        findings: Vec::new(),
        unproven: Vec::new(),
        ready: many(Kind::Task),
        tests: many(Kind::Hypothesis),
        goals: many(Kind::Goal),
        now: NOW,
    };
    let text = conclusion(&answer);
    for call in [
        "\n           1 more: hypha next\n",
        "\n           1 more: hypha find --linked t-9k2 --relation tests\n",
        "\n           1 more: hypha find --kind goal --status open\n",
    ] {
        assert!(text.contains(call), "{call} in {text}");
    }
    assert_eq!(text.lines().count(), 1 + 3 * (MOST_DELTA + 1));
}

#[test]
fn a_release_says_so_and_leaves_out_empty_lists() {
    let answer = Conclusion {
        ending: Ending::Released,
        task: node("t-9k2", Kind::Task, Status::Open, "Parse tables"),
        checkpoint: None,
        findings: Vec::new(),
        unproven: Vec::new(),
        ready: Vec::new(),
        tests: Vec::new(),
        goals: Vec::new(),
        now: NOW,
    };
    assert_eq!(conclusion(&answer), "released t-9k2 task open v1 p2 \"Parse tables\"\n");
}
