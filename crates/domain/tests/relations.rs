use hypha_domain::answers::Code;
use hypha_domain::kinds::{KINDS, Kind};
use hypha_domain::relations::{Item, RELATION_NAMES, RELATIONS, Relation, acyclic, admit, detach, item, relation_of};
use hypha_domain::statuses::Status;
use hypha_domain::values::{Link, Node};

fn node(id: &str, kind: Kind) -> Node {
    Node::new(id, kind, "a node")
}

fn at(id: &str, kind: Kind, status: Status) -> Node {
    Node {
        status,
        ..node(id, kind)
    }
}

fn allowed(relation: Relation, source: Kind, target: Kind) -> bool {
    match relation {
        Relation::Blocks => source.blocker() && target == Kind::Task,
        Relation::Answers => target == Kind::Question,
        Relation::Tests => source == Kind::Task && target == Kind::Hypothesis,
        Relation::Supersedes => source == target && [Kind::Finding, Kind::Decision, Kind::Summary].contains(&target),
        Relation::PartOf | Relation::DerivedFrom | Relation::Supports | Relation::Opposes | Relation::Relates => true,
    }
}

fn message(source: &Node, target: &Node, relation: Relation, successor: Option<&str>) -> String {
    admit(source, target, relation, successor)
        .err()
        .map_or_else(String::new, |failure| failure.message)
}

#[test]
fn every_relation_has_a_name_it_is_read_from() {
    assert_eq!(RELATIONS.map(Relation::name), RELATION_NAMES);
    for relation in RELATIONS {
        assert_eq!(relation_of(relation.name()), Ok(relation));
        assert_eq!(relation.to_string(), relation.name());
    }
    let failure = relation_of("causes").err();
    let failure = failure.map(|failure| (failure.code, failure.message));
    let expected = "causes is no relation: use one of blocks, part_of, derived_from, supports, opposes, supersedes, \
                    answers, tests, relates";
    assert_eq!(failure, Some((Code::Argument, expected.to_owned())));
}

#[test]
fn every_relation_between_every_two_kinds_is_admitted_as_its_constraints_say() {
    for relation in RELATIONS {
        for source in KINDS {
            for target in KINDS {
                let found = admit(&node("a-1", source), &node("b-1", target), relation, None);
                let expected = allowed(relation, source, target);
                assert_eq!(found.is_ok(), expected, "{source} {relation} {target}");
                assert!(found.err().is_none_or(|failure| failure.code == Code::Refused));
            }
        }
    }
}

#[test]
fn no_node_links_to_itself() {
    let task = node("t-1", Kind::Task);
    for relation in RELATIONS {
        assert!(admit(&task, &task, relation, None).is_err(), "{relation}");
    }
    assert_eq!(
        message(&task, &task, Relation::Relates, None),
        "t-1 cannot link to itself with relates: name two different nodes"
    );
}

#[test]
fn blocks_needs_a_blocker_and_an_open_task() {
    let task = node("t-2", Kind::Task);
    assert_eq!(
        message(&node("f-1", Kind::Finding), &task, Relation::Blocks, None),
        "f-1 is a finding and cannot block: only a goal, task, question or hypothesis blocks"
    );
    assert_eq!(
        message(
            &node("t-1", Kind::Task),
            &node("g-2", Kind::Goal),
            Relation::Blocks,
            None
        ),
        "g-2 is a goal: only a task is blocked"
    );
    for status in [Status::Claimed, Status::Done, Status::Dropped] {
        let target = at("t-2", Kind::Task, status);
        assert_eq!(
            message(&node("t-1", Kind::Task), &target, Relation::Blocks, None),
            format!("t-2 is {status}: only an open task is blocked")
        );
    }
    let settled = at("q-1", Kind::Question, Status::Answered);
    assert!(admit(&settled, &task, Relation::Blocks, None).is_ok());
}

#[test]
fn answers_and_tests_name_the_kinds_they_link() {
    assert_eq!(
        message(
            &node("f-1", Kind::Finding),
            &node("t-2", Kind::Task),
            Relation::Answers,
            None
        ),
        "t-2 is a task: answers links a node to a question"
    );
    assert_eq!(
        message(
            &node("g-1", Kind::Goal),
            &node("hy-2", Kind::Hypothesis),
            Relation::Tests,
            None
        ),
        "g-1 is a goal and hy-2 a hypothesis: tests links a task to a hypothesis"
    );
    assert_eq!(
        message(
            &node("t-1", Kind::Task),
            &node("q-2", Kind::Question),
            Relation::Tests,
            None
        ),
        "t-1 is a task and q-2 a question: tests links a task to a hypothesis"
    );
}

#[test]
fn supersedes_links_two_current_nodes_of_one_kind() {
    let finding = node("f-1", Kind::Finding);
    assert_eq!(
        message(&finding, &node("d-2", Kind::Decision), Relation::Supersedes, None),
        "f-1 is a finding and d-2 a decision: supersedes links two findings, two decisions or two summaries"
    );
    assert_eq!(
        message(
            &node("t-1", Kind::Task),
            &node("t-2", Kind::Task),
            Relation::Supersedes,
            None
        ),
        "t-1 is a task and t-2 a task: supersedes links two findings, two decisions or two summaries"
    );
    let retracted = at("f-1", Kind::Finding, Status::Retracted);
    assert_eq!(
        message(&retracted, &node("f-2", Kind::Finding), Relation::Supersedes, None),
        "f-1 is retracted: only a current finding supersedes"
    );
    let verified = at("f-2", Kind::Finding, Status::Verified);
    assert!(admit(&finding, &verified, Relation::Supersedes, None).is_ok());
}

#[test]
fn a_superseded_target_names_its_successor() {
    let finding = node("f-1", Kind::Finding);
    let superseded = at("f-2", Kind::Finding, Status::Superseded);
    assert_eq!(
        message(&finding, &superseded, Relation::Supersedes, Some("f-3")),
        "f-2 is superseded by f-3 already: supersede f-3 instead"
    );
    assert_eq!(
        message(&finding, &superseded, Relation::Supersedes, None),
        "f-2 is superseded: only a current finding is superseded"
    );
    let retracted = at("f-2", Kind::Finding, Status::Retracted);
    assert_eq!(
        message(&finding, &retracted, Relation::Supersedes, Some("f-3")),
        "f-2 is retracted: only a current finding is superseded"
    );
}

#[test]
fn a_blocks_link_that_closes_a_cycle_is_refused_with_the_shortest_cycle() {
    let links = [
        Link::new("t-a", Relation::Blocks, "t-b"),
        Link::new("t-b", Relation::Blocks, "t-c"),
        Link::new("t-a", Relation::Blocks, "t-c"),
        Link::new("t-c", Relation::PartOf, "t-a"),
    ];
    let failure = acyclic(&links, "t-c", "t-a").err();
    let failure = failure.map(|failure| (failure.code, failure.message));
    let message = "t-c blocks t-a would close a cycle, since t-a blocks t-c: unlink one of these first";
    assert_eq!(failure, Some((Code::Refused, message.to_owned())));
    let failure = acyclic(&links[..2], "t-c", "t-a").err().map(|failure| failure.message);
    assert_eq!(
        failure.as_deref(),
        Some("t-c blocks t-a would close a cycle, since t-a blocks t-b blocks t-c: unlink one of these first")
    );
}

#[test]
fn a_blocks_link_without_a_way_back_is_acyclic() {
    let links = [
        Link::new("t-a", Relation::Blocks, "t-b"),
        Link::new("t-b", Relation::Blocks, "t-c"),
        Link::new("t-a", Relation::Blocks, "t-c"),
        Link::new("t-c", Relation::PartOf, "t-a"),
    ];
    assert_eq!(acyclic(&links, "t-a", "t-c"), Ok(()));
    assert_eq!(acyclic(&links, "t-d", "t-a"), Ok(()));
    assert_eq!(acyclic(&[], "t-a", "t-b"), Ok(()));
}

#[test]
fn a_task_that_would_block_itself_is_refused_as_admit_refuses_it() {
    let alone = acyclic(&[], "t-a", "t-a").err();
    let linked = admit(
        &node("t-a", Kind::Task),
        &node("t-a", Kind::Task),
        Relation::Blocks,
        None,
    )
    .err();
    let message = "t-a cannot link to itself with blocks: name two different nodes";
    assert_eq!(alone.as_ref().map(|failure| failure.message.as_str()), Some(message));
    assert_eq!(alone, linked);
}

#[test]
fn a_supersedes_link_stays_and_every_other_comes_off() {
    for relation in RELATIONS {
        let link = Link::new("f-2", relation, "f-1");
        assert_eq!(detach(&link).is_ok(), relation != Relation::Supersedes, "{relation}");
    }
    let message = detach(&Link::new("f-2", Relation::Supersedes, "f-1"))
        .err()
        .map(|failure| failure.message);
    assert_eq!(
        message.as_deref(),
        Some("f-2 supersedes f-1 stays: supersede again with a new node instead")
    );
}

#[test]
fn a_link_item_names_a_relation_and_an_id_and_a_label_for_relates() {
    assert_eq!(item(" supersedes:f-31c "), Ok(Item::new(Relation::Supersedes, "f-31c")));
    let labelled = Item {
        label: "on".to_owned(),
        ..Item::new(Relation::Relates, "t-9k2")
    };
    assert_eq!(item("relates:t-9k2:on"), Ok(labelled));
    assert_eq!(item("relates : t-9k2 : "), Ok(Item::new(Relation::Relates, "t-9k2")));
}

#[test]
fn a_link_item_without_relation_or_id_or_with_a_stray_label_is_refused() {
    let messages = ["f-31c", "supersedes:", "causes:f-31c", "answers:q-4p1:yes"].map(|text| {
        item(text).err().map_or_else(
            || (false, String::new()),
            |failure| (failure.code == Code::Argument, failure.message),
        )
    });
    let malformed = "is no link: write <relation>:<id>, like supersedes:f-31cq or relates:t-9k2q:<label>";
    assert_eq!(
        messages,
        [
            (true, format!("\"f-31c\" {malformed}")),
            (true, format!("\"supersedes:\" {malformed}")),
            (
                true,
                "causes is no relation: use one of blocks, part_of, derived_from, supports, opposes, supersedes, \
                 answers, tests, relates"
                    .to_owned()
            ),
            (true, "only relates takes a label: write answers:q-4p1".to_owned()),
        ]
    );
}
