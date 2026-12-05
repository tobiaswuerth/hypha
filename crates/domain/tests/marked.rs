use std::collections::BTreeMap;

use hypha_domain::audit::{Survey, Trouble, audit};
use hypha_domain::kinds::Kind;
use hypha_domain::statuses::Status;
use hypha_domain::values::Node;

fn flagged(id: &str, status: Status) -> Node {
    Node {
        review: true,
        status,
        refs: vec!["src/a.rs#L1".to_owned()],
        ..Node::new(id, Kind::Finding, "Step")
    }
}

fn marked(survey: &Survey) -> Vec<(String, String)> {
    audit(survey)
        .into_iter()
        .filter(|concern| concern.trouble == Trouble::Marked)
        .map(|concern| (concern.subject, concern.command))
        .collect()
}

fn commands(survey: &Survey) -> Vec<String> {
    marked(survey).into_iter().map(|(_, command)| command).collect()
}

#[test]
fn while_the_project_is_driven_a_mark_stays_listed_with_its_cause_but_does_not_ask_the_human() {
    let nodes = vec![
        flagged("f-1", Status::Stated),
        flagged("f-2", Status::Stated),
        flagged("f-3", Status::Retracted),
    ];
    let causes = BTreeMap::from([("f-2".to_owned(), "f-9 was retracted: wrong".to_owned())]);
    let human = Survey {
        nodes: nodes.clone(),
        causes,
        actor: "human".to_owned(),
        human: true,
        driven: true,
        ..Survey::default()
    };
    let told = audit(&human);
    let marked: Vec<(&str, bool)> = told
        .iter()
        .filter(|concern| concern.trouble == Trouble::Marked)
        .map(|concern| (concern.subject.as_str(), concern.asking))
        .collect();
    assert_eq!(
        marked,
        [
            ("f-1 finding stated \"Step\"", false),
            ("f-2 finding stated \"Step\" \u{b7} f-9 was retracted: wrong", false),
            ("f-3 finding retracted \"Step\"", false),
        ]
    );
    assert_eq!(
        commands(&human),
        [
            "hypha update f-1 --reviewed",
            "hypha update f-2 --reviewed",
            "hypha update f-3 --reviewed"
        ]
    );
    let undriven = Survey {
        driven: false,
        ..human.clone()
    };
    assert!(audit(&undriven).iter().all(|concern| concern.asking));
    let agent = Survey {
        human: false,
        actor: "a".to_owned(),
        ..human
    };
    assert!(audit(&agent).iter().all(|concern| concern.asking));
}
