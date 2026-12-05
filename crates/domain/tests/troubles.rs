use std::collections::BTreeMap;
use std::error::Error;

use hypha_domain::audit::{Survey, TROUBLES, Trouble, audit};
use hypha_domain::kinds::Kind;
use hypha_domain::relations::Relation;
use hypha_domain::statuses::Status;
use hypha_domain::values::{Link, Node};

const NOW: i64 = 200_000;

fn node(id: &str, kind: Kind, status: Status) -> Node {
    Node {
        status,
        created_at: NOW,
        updated_at: NOW,
        ..Node::new(id, kind, "Step")
    }
}

fn settled(survey: &Survey) -> usize {
    audit(survey)
        .iter()
        .filter(|concern| concern.trouble == Trouble::Settled)
        .count()
}

#[test]
fn every_trouble_has_a_label_and_counts_one_and_many() {
    let labels: Vec<&str> = TROUBLES.iter().map(|trouble| trouble.label()).collect();
    assert_eq!(
        labels,
        [
            "MARKED",
            "STUCK",
            "EVIDENCE",
            "VERIFY",
            "OWN TEST",
            "CONTRADICT",
            "STALE",
            "SPLIT",
            "SETTLED",
            "UNTESTED",
            "SUMMARY",
            "IDLE"
        ]
    );
    let counted: Vec<String> = TROUBLES.iter().map(|trouble| trouble.counted(1)).collect();
    assert_eq!(
        counted,
        [
            "1 node marked for review",
            "1 task stuck after its runs and a planning round",
            "1 finding without evidence",
            "1 finding of a done task not verified",
            "1 finding verified by its author's test",
            "1 node both supported and opposed",
            "1 stale claim",
            "1 claim held over 2 h",
            "1 open goal with all its tasks settled",
            "1 hypothesis nothing tests",
            "1 area behind its summary",
            "1 ready task nobody took for a day",
        ]
    );
    let many: Vec<String> = TROUBLES.iter().map(|trouble| trouble.counted(2)).collect();
    assert_eq!(
        many,
        [
            "2 nodes marked for review",
            "2 tasks stuck after their runs and a planning round",
            "2 findings without evidence",
            "2 findings of done tasks not verified",
            "2 findings verified by their author's test",
            "2 nodes both supported and opposed",
            "2 stale claims",
            "2 claims held over 2 h",
            "2 open goals with all their tasks settled",
            "2 hypotheses nothing tests",
            "2 areas behind their summary",
            "2 ready tasks nobody took for a day",
        ]
    );
}

#[test]
fn a_driven_project_asks_the_human_only_what_no_role_or_rule_settles() {
    let handled = [Trouble::Settled, Trouble::Untested, Trouble::Behind, Trouble::Idle];
    let kept: Vec<Trouble> = TROUBLES.into_iter().filter(|trouble| !trouble.handled()).collect();
    assert_eq!(
        kept,
        [
            Trouble::Marked,
            Trouble::Stuck,
            Trouble::Unproven,
            Trouble::Unverified,
            Trouble::SelfVerified,
            Trouble::Contradicted,
            Trouble::Stale,
            Trouble::Long
        ]
    );
    assert!(handled.iter().all(|trouble| trouble.handled()));
    let goal = node("g-1", Kind::Goal, Status::Open);
    let done = node("t-1", Kind::Task, Status::Done);
    let links = vec![Link::new("t-1", Relation::PartOf, "g-1")];
    let agent = Survey {
        nodes: vec![goal, done],
        links,
        actor: "a".to_owned(),
        now: NOW,
        ..Survey::default()
    };
    let human = Survey {
        actor: "human".to_owned(),
        human: true,
        ..agent.clone()
    };
    assert_eq!(settled(&human), 1, "nobody drives it: the human checks the goal");
    let driven = Survey {
        driven: true,
        ..human.clone()
    };
    assert_eq!(settled(&driven), 0, "the rethink role checks it");
    let driven_agent = Survey { driven: true, ..agent };
    assert_eq!(settled(&driven_agent), 1, "an agent still sees it");
}

#[test]
fn a_task_the_survey_names_as_stuck_reaches_the_human_with_a_way_to_split_or_drop_it() -> Result<(), Box<dyn Error>> {
    let task = node("t-1", Kind::Task, Status::Open);
    let survey = Survey {
        nodes: vec![task],
        stuck: BTreeMap::from([("t-1".to_owned(), 2)]),
        actor: "human".to_owned(),
        human: true,
        driven: true,
        now: NOW,
        ..Survey::default()
    };
    let concerns = audit(&survey);
    let [concern] = concerns.as_slice() else {
        return Err(format!("{concerns:?}").into());
    };
    assert_eq!(concern.trouble, Trouble::Stuck);
    assert!(
        concern
            .subject
            .ends_with("2 runs without a result, and a planning round left it as it was")
    );
    assert_eq!(
        concern.command,
        "hypha add task \"<part>\" --parent t-1 --criterion \"<how to tell>\", or hypha update t-1 --status dropped"
    );
    let quiet = Survey {
        stuck: BTreeMap::new(),
        ..survey
    };
    assert_eq!(audit(&quiet), Vec::new());
    Ok(())
}
