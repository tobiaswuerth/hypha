use hypha_domain::answers::Code;
use hypha_domain::kinds::{KINDS, Kind};
use hypha_domain::statuses::{STATUSES, Status, joined, moved, status_among, status_of};

#[test]
fn every_status_has_a_name_it_is_read_from() {
    let names = STATUSES.map(Status::name);
    let expected = [
        "open",
        "met",
        "dropped",
        "claimed",
        "done",
        "answered",
        "supported",
        "refuted",
        "stated",
        "verified",
        "superseded",
        "retracted",
        "active",
        "acknowledged",
        "expired",
        "current",
        "later",
    ];
    assert_eq!(names, expected);
    for status in STATUSES {
        assert_eq!(Status::named(status.name()), Some(status));
        assert_eq!(status.to_string(), status.name());
    }
    assert_eq!(Status::named("ready"), None);
}

#[test]
fn every_kind_settles_in_the_statuses_that_no_longer_block() {
    let expected: [(Kind, &[Status]); 8] = [
        (Kind::Goal, &[Status::Met, Status::Dropped]),
        (Kind::Task, &[Status::Done, Status::Dropped]),
        (Kind::Question, &[Status::Answered, Status::Dropped]),
        (Kind::Hypothesis, &[Status::Supported, Status::Refuted, Status::Dropped]),
        (Kind::Finding, &[]),
        (Kind::Decision, &[]),
        (Kind::Hint, &[]),
        (Kind::Summary, &[]),
    ];
    for (kind, settled) in expected {
        let found: Vec<Status> = kind
            .statuses()
            .iter()
            .copied()
            .filter(|status| status.settled())
            .collect();
        assert_eq!(found, settled, "{kind}");
    }
}

#[test]
fn every_kind_is_current_in_the_statuses_that_still_hold() {
    let expected: [(Kind, &[Status]); 8] = [
        (Kind::Goal, &[]),
        (Kind::Task, &[]),
        (Kind::Question, &[]),
        (Kind::Hypothesis, &[]),
        (Kind::Finding, &[Status::Stated, Status::Verified]),
        (Kind::Decision, &[Status::Active]),
        (Kind::Hint, &[Status::Active]),
        (Kind::Summary, &[Status::Current]),
    ];
    for (kind, current) in expected {
        let found: Vec<Status> = kind
            .statuses()
            .iter()
            .copied()
            .filter(|status| status.current())
            .collect();
        assert_eq!(found, current, "{kind}");
    }
}

#[test]
fn a_status_is_read_for_a_kind_that_has_it() {
    for kind in KINDS {
        for &status in kind.statuses() {
            assert_eq!(status_of(kind, status.name()), Ok(status));
        }
    }
}

#[test]
fn a_status_the_kind_lacks_is_refused_with_the_ones_it_has() {
    let failure = status_of(Kind::Task, "met").err();
    let failure = failure.map(|failure| (failure.code, failure.message));
    let message = "a task has no status met: use one of open, claimed, done, dropped, later".to_owned();
    assert_eq!(failure, Some((Code::Argument, message)));
    assert!(status_of(Kind::Goal, "ready").is_err());
}

#[test]
fn statuses_are_joined_by_commas() {
    assert_eq!(joined(&[Status::Open, Status::Done]), "open, done");
    assert_eq!(joined(&[]), "");
}

#[test]
fn a_move_names_both_statuses() {
    assert_eq!(moved(Status::Active, Status::Acknowledged), "active -> acknowledged");
}

#[test]
fn a_status_is_read_for_a_kind_or_among_all_statuses() {
    assert_eq!(status_among(Some(Kind::Task), "claimed"), Ok(Status::Claimed));
    assert!(status_among(Some(Kind::Task), "met").is_err());
    for status in STATUSES {
        assert_eq!(status_among(None, status.name()), Ok(status));
    }
    let failure = status_among(None, "ready")
        .err()
        .map(|failure| (failure.code, failure.message));
    let message = "ready is no status: use one of open, met, dropped, claimed, done, answered, supported, refuted, \
                   stated, verified, superseded, retracted, active, acknowledged, expired, current, later";
    assert_eq!(failure, Some((Code::Argument, message.to_owned())));
}
