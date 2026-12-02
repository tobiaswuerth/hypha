use hypha_domain::ago::MINUTE;
use hypha_domain::answers::{Code, Failure};
use hypha_domain::fields::Field;
use hypha_domain::kinds::Kind;
use hypha_domain::ranking::{GRACE_SECONDS, STALE_SECONDS};
use hypha_domain::rules::{
    MOST_SIMILAR, Seizure, WITHDRAWN, alike, companions, moved_for, retraction, seize, verification, versioned,
};
use hypha_domain::statuses::Status;
use hypha_domain::values::{Claim, Node};

const NOW: i64 = 50_000;

fn message<T>(outcome: Result<T, Failure>) -> Option<(Code, String)> {
    outcome.err().map(|failure| (failure.code, failure.message))
}

fn finding(author: &str) -> Node {
    Node {
        author: author.to_owned(),
        ..Node::new("f-31c", Kind::Finding, "Spans need ruling lines")
    }
}

fn held(owner: &str, lease_until: i64, taken_at: i64) -> Node {
    Node {
        status: Status::Claimed,
        claim: Some(Claim {
            owner: owner.to_owned(),
            session: 4,
            lease_until,
            taken_at,
        }),
        ..Node::new("t-9k2", Kind::Task, "Parse tables")
    }
}

#[test]
fn content_changes_need_the_version_that_was_read() {
    let task = Node {
        version: 3,
        criterion: "every fixture parses".to_owned(),
        ..Node::new("t-9k2", Kind::Task, "Parse tables")
    };
    assert_eq!(versioned(&task, Some(3), &[Field::Title, Field::Tags]), Ok(()));
    assert_eq!(versioned(&task, None, &[Field::Tags, Field::Priority]), Ok(()));
    assert_eq!(versioned(&task, None, &[]), Ok(()));
    assert_eq!(
        message(versioned(&task, None, &[Field::Title, Field::Tags, Field::Body])),
        Some((
            Code::Argument,
            "changing the title and body of t-9k2 needs --version: run hypha show t-9k2 and pass the version it \
             shows"
                .to_owned()
        ))
    );
}

#[test]
fn a_stale_version_is_refused_with_the_node_as_it_is_now() {
    let task = Node {
        version: 3,
        body: "Use the ruling lines.".to_owned(),
        ..Node::new("t-9k2", Kind::Task, "Parse tables")
    };
    assert_eq!(
        message(versioned(&task, Some(2), &[Field::Priority])),
        Some((
            Code::Conflict,
            "t-9k2 is at v3, not v2: it changed since you read it; read it below, then retry with --version 3\n\
             t-9k2 task open v3 p2 \"Parse tables\"\nbody       Use the ruling lines."
                .to_owned()
        ))
    );
}

#[test]
fn a_version_ahead_of_the_node_is_refused_as_one_it_does_not_have_yet() {
    let task = Node {
        body: "Use the ruling lines.".to_owned(),
        ..Node::new("t-9k2q", Kind::Task, "Parse tables")
    };
    assert_eq!(
        message(versioned(&task, Some(3), &[Field::Title])),
        Some((
            Code::Conflict,
            "t-9k2q has no v3 yet, it is at v1: read it below, then retry with --version 1\n\
             t-9k2q task open v1 p2 \"Parse tables\"\nbody       Use the ruling lines."
                .to_owned()
        ))
    );
}

#[test]
fn a_reason_goes_with_a_status_and_a_test_with_verified() {
    assert_eq!(companions(Some(Status::Verified), None, Some("parse_spans")), Ok(()));
    assert_eq!(companions(Some(Status::Dropped), Some("moot"), None), Ok(()));
    assert_eq!(companions(None, None, None), Ok(()));
    let refusals = [
        companions(Some(Status::Retracted), None, Some("parse_spans")),
        companions(None, None, Some("parse_spans")),
        companions(None, Some("moot"), None),
    ]
    .map(message);
    assert_eq!(
        refusals,
        [
            Some((
                Code::Argument,
                "--test names the test that verifies a finding: pass it with --status verified".to_owned()
            )),
            Some((
                Code::Argument,
                "--test names the test that verifies a finding: pass it with --status verified".to_owned()
            )),
            Some((
                Code::Argument,
                "--reason says why the status changes: pass it with --status".to_owned()
            )),
        ]
    );
}

#[test]
fn a_move_carries_its_reason_when_there_is_one() {
    assert_eq!(
        moved_for(Status::Open, Status::Dropped, Some(" moot ")),
        "open -> dropped: moot"
    );
    assert_eq!(moved_for(Status::Open, Status::Dropped, Some(" ")), "open -> dropped");
    assert_eq!(moved_for(Status::Open, Status::Dropped, None), "open -> dropped");
}

#[test]
fn another_agent_verifies_or_the_author_names_a_test() {
    let stated = finding("a");
    assert_eq!(verification(&stated, "b", None), Ok(String::new()));
    assert_eq!(
        verification(&stated, "b", Some("parse_spans")),
        Ok("test parse_spans".to_owned())
    );
    assert_eq!(
        verification(&stated, "a", Some(" parse_spans ")),
        Ok("own test parse_spans".to_owned())
    );
    assert_eq!(
        message(verification(&stated, "a", None)),
        Some((
            Code::Refused,
            "f-31c is your own finding: another agent verifies it, or name the test that checks it with --test \
             <name>"
                .to_owned()
        ))
    );
    assert_eq!(
        message(verification(&stated, "b", Some(" "))).map(|(code, _)| code),
        Some(Code::Argument)
    );
}

#[test]
fn retracting_needs_a_reason_that_the_change_keeps() {
    let verified = Node {
        status: Status::Verified,
        ..finding("a")
    };
    assert_eq!(
        retraction(&verified, Some("the sample was wrong")),
        Ok("verified -> retracted: the sample was wrong".to_owned())
    );
    let refused = Some((
        Code::Argument,
        "retracting f-31c needs --reason: say why it no longer holds".to_owned(),
    ));
    assert_eq!(message(retraction(&verified, None)), refused);
    assert_eq!(message(retraction(&verified, Some("  "))), refused);
}

#[test]
fn a_claim_is_freed_by_its_owner_once_it_lapsed_by_the_human_or_once_stale() {
    let live = held("b", NOW + 10 * MINUTE, NOW - 20 * MINUTE);
    assert_eq!(seize(&live, "b", false, None, NOW), Ok(Seizure::Own));
    assert_eq!(seize(&live, "human", true, None, NOW), Ok(Seizure::Human));
    let lapsed = held("b", NOW - GRACE_SECONDS, NOW - 2 * STALE_SECONDS);
    assert_eq!(seize(&lapsed, "c", false, None, NOW), Ok(Seizure::Lapsed));
    let quiet = held("b", NOW + 10 * MINUTE, NOW - STALE_SECONDS);
    assert_eq!(
        seize(&quiet, "c", false, Some(NOW - STALE_SECONDS), NOW),
        Ok(Seizure::Stale)
    );
    let unowned = Node {
        claim: None,
        ..live.clone()
    };
    assert_eq!(seize(&unowned, "c", false, None, NOW), Ok(Seizure::Lapsed));
}

#[test]
fn a_live_claim_of_another_is_kept_and_the_refusal_names_holder_age_and_rule() {
    let live = held("b", NOW + 10 * MINUTE, NOW - 20 * MINUTE);
    let rule = |lapse: &str| {
        format!(
            "only b or the human frees it or takes it over, or anyone once its lease and 5 min of grace run out \
             (in {lapse}) or it went 1 h without a checkpoint; ask b with hypha add question \"<question>\" --to b"
        )
    };
    assert_eq!(
        message(seize(&live, "c", false, None, NOW)),
        Some((
            Code::Refused,
            format!(
                "t-9k2 is held by b, claimed 20 min ago, no checkpoint yet: {}",
                rule("15 min")
            )
        ))
    );
    assert_eq!(
        message(seize(&live, "c", false, Some(NOW - 5 * MINUTE), NOW)).map(|(_, text)| text),
        Some(format!(
            "t-9k2 is held by b, claimed 20 min ago, last checkpoint 5 min ago: {}",
            rule("15 min")
        ))
    );
    let graced = held("b", NOW - 2 * MINUTE, NOW - 20 * MINUTE);
    assert_eq!(
        message(seize(&graced, "c", false, None, NOW)).map(|(_, text)| text),
        Some(format!(
            "t-9k2 is held by b, claimed 20 min ago, no checkpoint yet: {}",
            rule("3 min")
        ))
    );
}

#[test]
fn a_strong_match_refuses_unless_distinct_and_weaker_ones_are_listed() {
    let strong = finding("a");
    let weak = Node::new("t-4b1", Kind::Task, "Parse spans");
    let found = vec![(strong.clone(), true), (weak.clone(), false)];
    assert_eq!(
        message(alike(Kind::Finding, found.clone(), &[], false)),
        Some((
            Code::Similar,
            "not added: f-31c \"Spans need ruling lines\" is similar: update or link f-31c, or add again with \
             --distinct"
                .to_owned()
        ))
    );
    assert_eq!(
        alike(Kind::Finding, found.clone(), &[], true),
        Ok(vec![strong, weak.clone()])
    );
    assert_eq!(
        alike(Kind::Finding, found, &["f-31c".to_owned()], false),
        Ok(vec![weak])
    );
}

#[test]
fn nodes_that_no_longer_hold_are_not_similar_and_the_list_is_cut() {
    let withdrawn: Vec<(Node, bool)> = WITHDRAWN
        .iter()
        .map(|&status| {
            let node = Node {
                status,
                ..Node::new("f-1", Kind::Finding, "Spans need ruling lines")
            };
            (node, true)
        })
        .collect();
    assert_eq!(alike(Kind::Finding, withdrawn, &[], false), Ok(Vec::new()));
    let many: Vec<(Node, bool)> = (0..5)
        .map(|place| (Node::new(&format!("t-{place}"), Kind::Task, "Parse spans"), false))
        .collect();
    let kept = alike(Kind::Task, many, &[], false).unwrap_or_default();
    let ids: Vec<&str> = kept.iter().map(|node| node.id.as_str()).collect();
    assert_eq!(ids.len(), MOST_SIMILAR);
    assert_eq!(ids, ["t-0", "t-1", "t-2"]);
}

#[test]
fn a_summary_is_never_refused_as_similar_since_it_replaces_the_one_of_its_area() {
    let other = Node::new("s-1", Kind::Summary, "Where ingest stands");
    assert_eq!(alike(Kind::Summary, vec![(other, true)], &[], false), Ok(Vec::new()));
}
