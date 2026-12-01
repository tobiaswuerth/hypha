use hypha_domain::ago::MINUTE;
use hypha_domain::fields::DEFAULT_PRIORITY;
use hypha_domain::kinds::{KINDS, Kind};
use hypha_domain::relations::Relation;
use hypha_domain::statuses::Status;
use hypha_domain::values::{Agent, EVERYONE, Link, Marker, Node, OPERATIONS, Operation};
use hypha_domain::work::NO_RESULT;

#[test]
fn a_new_node_starts_at_its_first_status_unclaimed_and_at_version_one() {
    for kind in KINDS {
        let node = Node::new("x-1", kind, "a title");
        assert_eq!(node.status, kind.initial());
        assert_eq!((node.version, node.priority, node.fence), (1, DEFAULT_PRIORITY, 0));
        assert_eq!((node.claim, node.review), (None, false));
        assert_eq!((node.id.as_str(), node.title.as_str()), ("x-1", "a title"));
    }
}

#[test]
fn a_finding_without_refs_or_a_finding_it_derives_from_lacks_evidence() {
    let bare = Node::new("f-1", Kind::Finding, "a finding");
    assert!(bare.lacks_evidence(&[]));
    assert!(bare.lacks_evidence(&[Kind::Task]));
    assert!(!bare.lacks_evidence(&[Kind::Task, Kind::Finding]));
    let referenced = Node {
        refs: vec!["src/a.rs#L10-20".to_owned()],
        ..bare
    };
    assert!(!referenced.lacks_evidence(&[]));
    assert!(!Node::new("t-1", Kind::Task, "a task").lacks_evidence(&[]));
}

#[test]
fn a_finding_of_no_result_asks_for_no_evidence() {
    let none = Node::new("f-1", Kind::Finding, &format!("{NO_RESULT}the fixtures are gone"));
    assert!(none.no_result());
    assert!(!none.lacks_evidence(&[Kind::Task]));
    let task = Node::new("t-1", Kind::Task, &format!("{NO_RESULT}a task"));
    assert!(!task.no_result());
    assert!(!Node::new("f-2", Kind::Finding, "No results yet").no_result());
}

#[test]
fn a_finding_that_no_longer_holds_asks_for_no_evidence() {
    for status in [Status::Superseded, Status::Retracted] {
        let withdrawn = Node {
            status,
            ..Node::new("f-1", Kind::Finding, "a finding")
        };
        assert!(!withdrawn.lacks_evidence(&[]));
    }
    let verified = Node {
        status: Status::Verified,
        ..Node::new("f-1", Kind::Finding, "a finding")
    };
    assert!(verified.lacks_evidence(&[]));
}

#[test]
fn a_new_link_has_no_label_yet() {
    let link = Link::new("f-2", Relation::DerivedFrom, "t-1");
    assert_eq!(
        (link.source.as_str(), link.relation, link.target.as_str()),
        ("f-2", Relation::DerivedFrom, "t-1")
    );
    assert_eq!((link.label.as_str(), link.author.as_str(), link.seq), ("", "", 0));
}

#[test]
fn every_operation_of_the_change_log_has_a_name_it_is_read_from() {
    let names = OPERATIONS.map(Operation::name);
    assert_eq!(
        names,
        [
            "add",
            "edit",
            "status",
            "link",
            "unlink",
            "claim",
            "release",
            "conclude",
            "checkpoint",
            "review",
            "verify",
            "supersede",
            "retract",
            "hint",
        ]
    );
    for operation in OPERATIONS {
        assert_eq!(Operation::named(operation.name()), Some(operation));
    }
    assert_eq!(Operation::named("delete"), None);
}

#[test]
fn every_marker_reads_in_brackets() {
    let markers = [
        Marker::Review,
        Marker::Claimed {
            owner: "b".to_owned(),
            left: 12 * MINUTE,
        },
        Marker::LeaseExpired,
        Marker::NoEvidence,
        Marker::Checkpointed { elapsed: 10 * MINUTE },
        Marker::Checkpointed { elapsed: 5 },
    ]
    .map(|marker| marker.to_string());
    assert_eq!(
        markers,
        [
            "[review]",
            "[claimed by b, 12 min left]",
            "[lease expired]",
            "[no evidence]",
            "[checkpoint 10 min ago]",
            "[checkpoint just now]",
        ]
    );
}

#[test]
fn another_recent_process_under_the_same_name_crowds_the_agent() {
    let agent = Agent {
        name: "a".to_owned(),
        seen: 0,
        last_at: 1_000,
        session: 7,
    };
    assert!(agent.crowded(8, 1_000 + 899, 900));
    assert!(!agent.crowded(8, 1_000 + 900, 900));
    assert!(!agent.crowded(7, 1_000, 900));
    assert!(!agent.crowded(0, 1_000, 900));
    let quiet = Agent { session: 0, ..agent };
    assert!(!quiet.crowded(8, 1_000, 900));
    assert_eq!(EVERYONE, "all");
}
