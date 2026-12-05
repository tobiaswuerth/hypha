use hypha_domain::ago::{HOUR, MINUTE};
use hypha_domain::kinds::Kind;
use hypha_domain::ranking::{Candidate, GRACE_SECONDS, STALE_SECONDS, live, rank, reasons, stale};
use hypha_domain::statuses::Status;
use hypha_domain::values::{Claim, Node};

const NOW: i64 = 100 * HOUR;

fn task(id: &str) -> Node {
    Node {
        created_at: NOW,
        ..Node::new(id, Kind::Task, "a task")
    }
}

fn claim(owner: &str, lease_until: i64) -> Claim {
    Claim {
        owner: owner.to_owned(),
        session: 0,
        lease_until,
        taken_at: NOW - HOUR,
    }
}

fn claimed(id: &str, owner: &str, lease_until: i64) -> Node {
    Node {
        status: Status::Claimed,
        claim: Some(claim(owner, lease_until)),
        ..task(id)
    }
}

fn candidate(task: Node) -> Candidate {
    Candidate {
        task,
        unblocks: 0,
        neighbours: Vec::new(),
    }
}

fn order(candidates: Vec<Candidate>) -> Vec<String> {
    rank(candidates, NOW)
        .into_iter()
        .map(|candidate| candidate.task.id)
        .collect()
}

#[test]
fn a_claim_lives_through_its_lease_and_the_grace_after_it() {
    assert!(live(&claim("b", NOW + 1), NOW));
    assert!(live(&claim("b", NOW - GRACE_SECONDS + 1), NOW));
    assert!(!live(&claim("b", NOW - GRACE_SECONDS), NOW));
    assert!(!live(&claim("b", i64::MIN), i64::MAX));
}

#[test]
fn a_claim_is_stale_after_an_hour_without_claim_or_checkpoint() {
    let held = Claim {
        taken_at: NOW - STALE_SECONDS,
        ..claim("b", NOW + HOUR)
    };
    assert!(stale(&held, None, NOW));
    assert!(stale(&held, Some(NOW - 2 * STALE_SECONDS), NOW));
    assert!(!stale(&held, Some(NOW - 10 * MINUTE), NOW));
    assert!(!stale(&held, None, NOW - 1));
}

#[test]
fn open_tasks_come_before_lapsed_claims_whatever_their_priority() {
    let lapsed = Node {
        priority: 1,
        ..claimed("t-lapsed", "b", NOW - HOUR)
    };
    let open = Node {
        priority: 3,
        ..task("t-open")
    };
    assert_eq!(order(vec![candidate(lapsed), candidate(open)]), ["t-open", "t-lapsed"]);
}

#[test]
fn tasks_rank_by_priority_unblocking_spread_age_and_creation() {
    let first = Node {
        priority: 1,
        ..task("t-high")
    };
    let unblocking = Candidate {
        unblocks: 3,
        ..candidate(task("t-unblocks"))
    };
    let crowded = Candidate {
        neighbours: vec!["b".to_owned()],
        ..candidate(task("t-crowded"))
    };
    let older = Node {
        created_at: NOW - 2 * HOUR,
        created_seq: 9,
        ..task("t-older")
    };
    let younger = Node {
        created_at: NOW - 30 * MINUTE,
        created_seq: 3,
        ..task("t-younger")
    };
    let newest = Node {
        created_seq: 5,
        ..task("t-newest")
    };
    let candidates = vec![
        crowded,
        candidate(newest),
        candidate(younger),
        candidate(older),
        unblocking,
        candidate(first),
    ];
    assert_eq!(
        order(candidates),
        ["t-high", "t-unblocks", "t-older", "t-younger", "t-newest", "t-crowded"]
    );
}

#[test]
fn reasons_name_priority_unblocking_neighbours_and_age() {
    let busy = Candidate {
        task: Node {
            priority: 1,
            created_at: NOW - 2 * HOUR - MINUTE,
            ..task("t-1")
        },
        unblocks: 3,
        neighbours: vec!["c".to_owned(), "b".to_owned(), "c".to_owned()],
    };
    assert_eq!(reasons(&busy, NOW), "p1 · unblocks 3 · b, c in area · 2 h old");
    assert_eq!(reasons(&candidate(task("t-2")), NOW), "p2");
}

#[test]
fn reasons_of_a_lapsed_claim_name_its_owner_and_when_it_expired() {
    let lapsed = candidate(claimed("t-1", "b", NOW - 10 * MINUTE));
    assert_eq!(reasons(&lapsed, NOW), "p2 · claim of b expired 10 min ago");
}
