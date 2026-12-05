use hypha_domain::answers::{Code, Failure};
use hypha_domain::kinds::{KINDS, Kind};
use hypha_domain::statuses::{STATUSES, Status, TRANSITIONS, Transition, transition};
use hypha_domain::values::Node;

const MANUAL: [(Kind, Status, Status); 27] = [
    (Kind::Goal, Status::Open, Status::Met),
    (Kind::Goal, Status::Met, Status::Open),
    (Kind::Goal, Status::Open, Status::Dropped),
    (Kind::Goal, Status::Dropped, Status::Open),
    (Kind::Goal, Status::Open, Status::Later),
    (Kind::Goal, Status::Later, Status::Open),
    (Kind::Task, Status::Open, Status::Dropped),
    (Kind::Task, Status::Dropped, Status::Open),
    (Kind::Task, Status::Done, Status::Open),
    (Kind::Task, Status::Open, Status::Later),
    (Kind::Task, Status::Later, Status::Open),
    (Kind::Question, Status::Open, Status::Answered),
    (Kind::Question, Status::Answered, Status::Open),
    (Kind::Question, Status::Open, Status::Dropped),
    (Kind::Question, Status::Dropped, Status::Open),
    (Kind::Hypothesis, Status::Open, Status::Supported),
    (Kind::Hypothesis, Status::Supported, Status::Open),
    (Kind::Hypothesis, Status::Open, Status::Refuted),
    (Kind::Hypothesis, Status::Refuted, Status::Open),
    (Kind::Hypothesis, Status::Open, Status::Dropped),
    (Kind::Hypothesis, Status::Dropped, Status::Open),
    (Kind::Finding, Status::Stated, Status::Verified),
    (Kind::Finding, Status::Stated, Status::Retracted),
    (Kind::Finding, Status::Verified, Status::Retracted),
    (Kind::Hint, Status::Active, Status::Acknowledged),
    (Kind::Hint, Status::Active, Status::Expired),
    (Kind::Hint, Status::Acknowledged, Status::Expired),
];

fn at(kind: Kind, status: Status) -> Node {
    Node {
        status,
        ..Node::new(&format!("{}-1", kind.prefix()), kind, "a node")
    }
}

fn refusal(kind: Kind, from: Status, to: Status) -> Option<Failure> {
    transition(&at(kind, from), to).err()
}

fn expected_code(kind: Kind, from: Status, to: Status) -> Result<Transition, Code> {
    if !kind.statuses().contains(&to) {
        Err(Code::Argument)
    } else if from == to || matches!(to, Status::Claimed | Status::Done | Status::Superseded) {
        Err(Code::Refused)
    } else if from == Status::Claimed {
        Ok(Transition::Freeing)
    } else if MANUAL.contains(&(kind, from, to)) {
        Ok(Transition::Manual)
    } else {
        Err(Code::Refused)
    }
}

#[test]
fn every_transition_of_every_kind_is_allowed_or_refused_as_the_table_says() {
    for kind in KINDS {
        for &from in kind.statuses() {
            for to in STATUSES {
                let found = transition(&at(kind, from), to).map_err(|failure| failure.code);
                assert_eq!(found, expected_code(kind, from, to), "{kind} {from} -> {to}");
            }
        }
    }
    assert_eq!(TRANSITIONS, MANUAL);
}

#[test]
fn a_status_the_kind_lacks_is_named_with_the_ones_it_has() {
    let message = refusal(Kind::Task, Status::Open, Status::Met).map(|failure| failure.message);
    let expected = "t-1 is a task, which has no status met: use one of open, claimed, done, dropped, later";
    assert_eq!(message.as_deref(), Some(expected));
}

#[test]
fn the_same_status_again_changes_nothing() {
    let message = refusal(Kind::Goal, Status::Met, Status::Met).map(|failure| failure.message);
    assert_eq!(message.as_deref(), Some("g-1 is met already: nothing to change"));
}

#[test]
fn claimed_done_and_superseded_name_the_verb_that_sets_them() {
    let messages = [
        refusal(Kind::Task, Status::Open, Status::Claimed),
        refusal(Kind::Task, Status::Claimed, Status::Done),
        refusal(Kind::Task, Status::Open, Status::Done),
        refusal(Kind::Finding, Status::Stated, Status::Superseded),
    ]
    .map(|failure| failure.map_or_else(String::new, |failure| failure.message));
    assert_eq!(
        messages,
        [
            "t-1 is claimed only by next: run hypha next --task t-1",
            "t-1 is done only by conclude: run hypha conclude --task t-1",
            "t-1 is done only by conclude: claim it with hypha next --task t-1, then run hypha conclude",
            "f-1 is superseded only by a supersedes link: hypha add finding \"<title>\" --supersedes f-1",
        ]
    );
}

#[test]
fn a_node_that_is_no_longer_current_is_not_sent_to_supersede_it() {
    let message = refusal(Kind::Finding, Status::Retracted, Status::Superseded).map(|failure| failure.message);
    assert_eq!(
        message.as_deref(),
        Some("f-1 is retracted, and only a current finding is superseded: add a new finding instead")
    );
}

#[test]
fn a_refused_transition_names_what_update_allows_from_there() {
    let message = refusal(Kind::Task, Status::Done, Status::Dropped).map(|failure| failure.message);
    assert_eq!(
        message.as_deref(),
        Some("t-1 cannot go from done to dropped: from done, update allows open")
    );
}

#[test]
fn a_status_no_update_leaves_says_to_add_a_new_node() {
    let message = refusal(Kind::Finding, Status::Retracted, Status::Stated).map(|failure| failure.message);
    assert_eq!(
        message.as_deref(),
        Some("f-1 cannot go from retracted to stated: no update leaves retracted; add a new finding instead")
    );
}

#[test]
fn freeing_a_claimed_task_is_told_apart_from_a_manual_change() {
    assert_eq!(
        transition(&at(Kind::Task, Status::Claimed), Status::Open),
        Ok(Transition::Freeing)
    );
    assert_eq!(
        transition(&at(Kind::Task, Status::Claimed), Status::Dropped),
        Ok(Transition::Freeing)
    );
    assert_eq!(
        transition(&at(Kind::Task, Status::Open), Status::Dropped),
        Ok(Transition::Manual)
    );
}
