use std::collections::BTreeMap;

use hypha_domain::audit::{Survey, Trouble, audit};
use hypha_domain::kinds::Kind;
use hypha_domain::policy::{Key, USUAL};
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

fn pair(subject: &str, command: &str) -> (String, String) {
    (subject.to_owned(), command.to_owned())
}

fn commands(survey: &Survey) -> Vec<String> {
    marked(survey).into_iter().map(|(_, command)| command).collect()
}

#[test]
fn while_the_project_is_driven_the_human_clears_a_mark_only_once_the_review_runs_left_it_marked() {
    let nodes = vec![
        flagged("f-1", Status::Stated),
        flagged("f-2", Status::Stated),
        flagged("f-3", Status::Retracted),
        flagged("f-4", Status::Stated),
    ];
    let marks = BTreeMap::from([("f-1".to_owned(), 1), ("f-2".to_owned(), 2), ("f-3".to_owned(), 0)]);
    let causes = BTreeMap::from([("f-2".to_owned(), "f-9 was retracted: wrong".to_owned())]);
    let human = Survey {
        nodes: nodes.clone(),
        marks: marks.clone(),
        causes,
        actor: "human".to_owned(),
        human: true,
        driven: true,
        ..Survey::default()
    };
    assert_eq!(
        marked(&human),
        [
            pair(
                "f-2 finding stated \"Step\" · f-9 was retracted: wrong · 2 reviews left it marked",
                "hypha update f-2 --reviewed"
            ),
            pair(
                "f-3 finding retracted \"Step\" · 0 reviews left it marked",
                "hypha update f-3 --reviewed"
            ),
        ]
    );
    let patient = Survey {
        policy: USUAL.with(Key::Reviews, 3),
        ..human.clone()
    };
    assert_eq!(
        commands(&patient),
        ["hypha update f-3 --reviewed"],
        "the policy waits for a third review"
    );
    let undriven = Survey { driven: false, ..human };
    assert_eq!(
        marked(&undriven)
            .into_iter()
            .map(|(subject, _)| subject)
            .collect::<Vec<_>>(),
        [
            "f-1 finding stated \"Step\"",
            "f-2 finding stated \"Step\" · f-9 was retracted: wrong",
            "f-3 finding retracted \"Step\"",
            "f-4 finding stated \"Step\"",
        ]
    );
    let agent = Survey {
        nodes,
        marks,
        actor: "a".to_owned(),
        driven: true,
        ..Survey::default()
    };
    assert_eq!(commands(&agent).len(), 4);
}
