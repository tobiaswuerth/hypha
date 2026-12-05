use hypha_domain::jobs::Yield;
use hypha_domain::kinds::Kind;
use hypha_domain::marks::{awaits_recheck, cleared, gone, rechecks, waiting};
use hypha_domain::profiles::{PLAN, REVIEW};
use hypha_domain::render::jobs::{rechecked, under_mark};
use hypha_domain::statuses::Status;
use hypha_domain::values::{Job, Node};

fn marked(status: Status) -> Node {
    Node {
        review: true,
        status,
        ..Node::new("f-0002", Kind::Finding, "Tables parse")
    }
}

fn run(profile: &str, node: &str, started_seq: i64, ended_at: i64) -> Job {
    Job {
        started_seq,
        ended_at,
        ..Job::new("a", profile, node, 5)
    }
}

fn review(started_seq: i64, ended_at: i64) -> Job {
    run(REVIEW.name, "f-0002", started_seq, ended_at)
}

fn lost(started_seq: i64, ended_at: i64) -> Job {
    Job {
        result: Yield::Lost.name().to_owned(),
        ..review(started_seq, ended_at)
    }
}

#[test]
fn a_retracted_superseded_or_dropped_node_is_gone_and_no_other_is() {
    for status in [Status::Retracted, Status::Superseded, Status::Dropped] {
        assert!(gone(status), "{status}");
    }
    for status in [
        Status::Stated,
        Status::Open,
        Status::Done,
        Status::Verified,
        Status::Claimed,
    ] {
        assert!(!gone(status), "{status}");
    }
}

#[test]
fn a_mark_is_cleared_when_the_flag_is_down_or_the_node_is_gone() {
    assert!(!cleared(&marked(Status::Stated)));
    let down = Node {
        review: false,
        ..marked(Status::Stated)
    };
    assert!(cleared(&down));
    assert!(cleared(&marked(Status::Retracted)));
    assert!(cleared(&marked(Status::Superseded)));
    assert!(cleared(&marked(Status::Dropped)));
}

#[test]
fn only_a_marked_node_that_is_not_gone_waits_while_fewer_review_runs_than_the_policy_allows_left_it_marked() {
    assert!(waiting(&marked(Status::Stated), 0, 2));
    assert!(waiting(&marked(Status::Stated), 1, 2));
    assert!(!waiting(&marked(Status::Stated), 2, 2));
    assert!(!waiting(&marked(Status::Stated), 0, 0));
    assert!(!waiting(&marked(Status::Retracted), 0, 2));
    let down = Node {
        review: false,
        ..marked(Status::Stated)
    };
    assert!(!waiting(&down, 0, 2));
}

#[test]
fn review_runs_count_from_the_change_that_marked_the_node_and_only_when_they_took_it_and_finished() {
    let node = marked(Status::Stated);
    let jobs = [
        review(9, 160),
        review(10, 160),
        review(12, 170),
        review(15, 0),
        lost(16, 180),
        run(PLAN.name, "f-0002", 12, 170),
        run(REVIEW.name, "f-0003", 12, 170),
    ];
    assert_eq!(
        rechecks(&node, 10, &jobs),
        2,
        "a run that never ended or was lost is no recheck"
    );
    assert_eq!(rechecks(&node, 13, &jobs), 0);
    assert_eq!(rechecks(&node, 99, &jobs), 0);
    assert_eq!(rechecks(&node, 0, &jobs), 3);
}

#[test]
fn a_marked_node_awaits_a_recheck_while_no_review_of_it_runs_and_fewer_runs_than_allowed_left_it_marked() {
    let node = marked(Status::Stated);
    let live = vec!["a".to_owned()];
    assert!(awaits_recheck(&node, 10, &[], &live, 2));
    assert!(awaits_recheck(&node, 10, &[review(10, 160)], &live, 2));
    assert!(!awaits_recheck(
        &node,
        10,
        &[review(10, 160), review(12, 170)],
        &live,
        2
    ));
    assert!(awaits_recheck(&node, 10, &[review(10, 160), review(12, 170)], &live, 3));
    assert!(awaits_recheck(&node, 13, &[review(10, 160), review(12, 170)], &live, 2));
    assert!(!awaits_recheck(&node, 10, &[review(12, 0)], &live, 2), "one runs");
    assert!(
        awaits_recheck(&node, 10, &[review(12, 0)], &[], 2),
        "a run that never ended is no recheck"
    );
    assert!(
        awaits_recheck(&node, 10, &[review(10, 160), lost(12, 170), lost(13, 175)], &[], 2),
        "a lost run leaves the node in the queue"
    );
    assert!(
        !awaits_recheck(&node, 10, &[], &live, 0),
        "the policy asks for no review"
    );
    assert!(!awaits_recheck(&marked(Status::Retracted), 10, &[], &live, 2));
    let down = Node { review: false, ..node };
    assert!(!awaits_recheck(&down, 10, &[], &live, 2));
}

#[test]
fn a_run_says_whether_it_cleared_the_mark_or_left_the_node_marked() {
    assert_eq!(rechecked("a", "f-0002", true), "a cleared the mark of f-0002\n");
    assert_eq!(rechecked("a", "f-0002", false), "a left f-0002 marked\n");
}

#[test]
fn the_brief_of_a_marked_node_names_it_the_cause_and_what_to_do_and_shows_the_node() {
    let node = marked(Status::Stated);
    let shown = "f-0002 finding stated v1 p2 \"Tables parse\"\n";
    assert_eq!(
        under_mark(&node, "f-0001 was superseded by f-0003", shown),
        "f-0002 \"Tables parse\" is marked for review: f-0001 was superseded by f-0003.\nWhat it rests on changed: \
         read the node, and what replaced its source, before you decide.\n\nf-0002 finding stated v1 p2 \"Tables \
         parse\"\n"
    );
    assert_eq!(
        under_mark(&node, "", shown),
        "f-0002 \"Tables parse\" is marked for review.\nWhat it rests on changed: read the node, and what replaced \
         its source, before you decide.\n\nf-0002 finding stated v1 p2 \"Tables parse\"\n"
    );
}
