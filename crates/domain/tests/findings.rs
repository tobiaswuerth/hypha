use hypha_domain::audit::{Survey, Trouble, audit};
use hypha_domain::kinds::Kind;
use hypha_domain::relations::Relation;
use hypha_domain::statuses::Status;
use hypha_domain::values::{Link, Node};
use hypha_domain::work::NO_RESULT;

const NONE: [(String, String); 0] = [];

fn node(id: &str, kind: Kind, status: Status) -> Node {
    Node {
        status,
        refs: vec!["src/a.rs#L1".to_owned()],
        ..Node::new(id, kind, "Step")
    }
}

fn found(nodes: Vec<Node>, links: Vec<Link>, trouble: Trouble) -> Vec<(String, String)> {
    let survey = Survey {
        nodes,
        links,
        actor: "a".to_owned(),
        ..Survey::default()
    };
    audit(&survey)
        .into_iter()
        .filter(|concern| concern.trouble == trouble)
        .map(|concern| (concern.subject, concern.command))
        .collect()
}

fn pair(subject: &str, command: &str) -> (String, String) {
    (subject.to_owned(), command.to_owned())
}

#[test]
fn a_contradiction_ends_when_one_side_no_longer_holds() {
    let nodes = vec![
        node("hy-1", Kind::Hypothesis, Status::Open),
        node("hy-2", Kind::Hypothesis, Status::Open),
        node("f-1", Kind::Finding, Status::Retracted),
        node("f-2", Kind::Finding, Status::Stated),
        node("f-3", Kind::Finding, Status::Verified),
        node("f-4", Kind::Finding, Status::Superseded),
    ];
    let links = vec![
        Link::new("f-1", Relation::Supports, "hy-1"),
        Link::new("f-2", Relation::Opposes, "hy-1"),
        Link::new("f-3", Relation::Supports, "hy-2"),
        Link::new("f-4", Relation::Opposes, "hy-2"),
    ];
    assert_eq!(found(nodes, links, Trouble::Contradicted), NONE);
}

#[test]
fn the_author_of_a_finding_is_told_that_another_agent_verifies_it() {
    let own = Node {
        author: "a".to_owned(),
        ..node("f-1", Kind::Finding, Status::Stated)
    };
    let other = Node {
        author: "b".to_owned(),
        ..node("f-2", Kind::Finding, Status::Stated)
    };
    let nodes = vec![node("t-1", Kind::Task, Status::Done), own, other];
    let links = vec![
        Link::new("f-1", Relation::DerivedFrom, "t-1"),
        Link::new("f-2", Relation::DerivedFrom, "t-1"),
    ];
    assert_eq!(
        found(nodes, links, Trouble::Unverified),
        [
            pair(
                "f-1 finding stated \"Step\" · from t-1",
                "another agent verifies it, or hypha update f-1 --status verified --test <name>"
            ),
            pair(
                "f-2 finding stated \"Step\" · from t-1",
                "hypha update f-2 --status verified"
            ),
        ]
    );
}

#[test]
fn a_finding_of_no_result_asks_for_no_evidence_and_no_verification() {
    let none = Node {
        title: format!("{NO_RESULT}the fixtures are gone"),
        refs: Vec::new(),
        ..node("f-1", Kind::Finding, Status::Stated)
    };
    let nodes = vec![node("t-1", Kind::Task, Status::Done), none];
    let links = vec![Link::new("f-1", Relation::DerivedFrom, "t-1")];
    assert_eq!(found(nodes.clone(), links.clone(), Trouble::Unproven), NONE);
    assert_eq!(found(nodes, links, Trouble::Unverified), NONE);
}
