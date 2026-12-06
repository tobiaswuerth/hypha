use std::collections::BTreeMap;
use std::error::Error;

use hypha_domain::audit::{Survey, TROUBLES, Trouble, audit};
use hypha_domain::kinds::Kind;
use hypha_domain::relations::Relation;
use hypha_domain::statuses::Status;
use hypha_domain::values::{Lease, Link, Node};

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
            "DEADLOCK",
            "MARKED",
            "STUCK",
            "UNMET",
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
            "1 deadlock of tasks that wait on each other",
            "1 node marked for review",
            "1 task stuck after its runs and a planning round",
            "1 goal with all its tasks settled that two planning rounds left unmet",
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
            "2 deadlocks of tasks that wait on each other",
            "2 nodes marked for review",
            "2 tasks stuck after their runs and a planning round",
            "2 goals with all their tasks settled that two planning rounds left unmet",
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
            Trouble::Deadlock,
            Trouble::Marked,
            Trouble::Stuck,
            Trouble::Unmet,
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

fn cycle() -> Survey {
    let links = vec![
        Link {
            seq: 3,
            ..Link::new("t-1", Relation::Blocks, "t-2")
        },
        Link {
            seq: 7,
            ..Link::new("t-2", Relation::PartOf, "g-1")
        },
        Link {
            seq: 8,
            ..Link::new("g-1", Relation::Blocks, "t-1")
        },
    ];
    Survey {
        nodes: vec![
            node("t-1", Kind::Task, Status::Open),
            node("t-2", Kind::Task, Status::Open),
            node("g-1", Kind::Goal, Status::Open),
        ],
        links,
        actor: "human".to_owned(),
        human: true,
        now: NOW,
        ..Survey::default()
    }
}

fn deadlocks(survey: &Survey) -> Vec<(String, String)> {
    audit(survey)
        .into_iter()
        .filter(|concern| concern.trouble == Trouble::Deadlock)
        .map(|concern| (concern.subject, concern.command))
        .collect()
}

fn round(until: i64, seq: i64) -> Lease {
    Lease {
        name: "plan".to_owned(),
        owner: "a".to_owned(),
        until,
        seq,
    }
}

#[test]
fn a_cycle_of_waiting_is_a_concern_with_the_command_that_unlinks_its_newest_link() {
    let wanted = vec![(
        "g-1 \"Step\", t-1 \"Step\", t-2 \"Step\" wait on each other".to_owned(),
        "hypha update g-1 --unlink blocks:t-1".to_owned(),
    )];
    assert_eq!(
        deadlocks(&cycle()),
        wanted,
        "nobody drives it: the human unlinks at once"
    );
    let agent = Survey {
        actor: "a".to_owned(),
        human: false,
        driven: true,
        ..cycle()
    };
    assert_eq!(deadlocks(&agent), wanted, "an agent always sees it");
}

#[test]
fn a_driven_project_shows_the_human_a_cycle_only_once_a_planning_round_left_it_in_place() {
    let driven = Survey {
        driven: true,
        ..cycle()
    };
    assert_eq!(deadlocks(&driven), Vec::new(), "no round has seen it");
    let running = Survey {
        round: Some(round(NOW + 60, 9)),
        ..driven.clone()
    };
    assert_eq!(deadlocks(&running), Vec::new(), "a round is still planning");
    let older = Survey {
        round: Some(round(NOW, 7)),
        ..driven.clone()
    };
    assert_eq!(deadlocks(&older), Vec::new(), "the round began before the newest link");
    let ended = Survey {
        round: Some(round(NOW, 8)),
        ..driven
    };
    assert_eq!(deadlocks(&ended).len(), 1);
}

#[test]
fn a_cycle_of_settled_nodes_is_no_concern() {
    let survey = Survey {
        nodes: vec![
            node("t-1", Kind::Task, Status::Done),
            node("t-2", Kind::Task, Status::Open),
            node("g-1", Kind::Goal, Status::Open),
        ],
        ..cycle()
    };
    assert_eq!(deadlocks(&survey), Vec::new());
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

#[test]
fn a_goal_the_survey_names_as_unmet_reaches_the_human_of_a_driven_project_with_its_ways_on()
-> Result<(), Box<dyn Error>> {
    let goal = node("g-1", Kind::Goal, Status::Open);
    let done = node("t-1", Kind::Task, Status::Done);
    let survey = Survey {
        nodes: vec![goal, done],
        links: vec![Link::new("t-1", Relation::PartOf, "g-1")],
        unmet: BTreeMap::from([("g-1".to_owned(), 2)]),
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
    assert_eq!(concern.trouble, Trouble::Unmet);
    assert!(concern.asking);
    assert!(
        concern
            .subject
            .ends_with("its tasks are all settled, and 2 planning rounds left it unmet"),
        "{}",
        concern.subject
    );
    assert_eq!(
        concern.command,
        "hypha add task \"<another way>\" --parent g-1 --criterion \"<how to tell>\", or hypha update g-1 --status met"
    );
    let agent = Survey {
        actor: "a".to_owned(),
        human: false,
        ..survey.clone()
    };
    let told: Vec<Trouble> = audit(&agent).iter().map(|concern| concern.trouble).collect();
    assert_eq!(
        told,
        [Trouble::Unmet],
        "an unmet goal is not a settled goal to check besides"
    );
    let quiet = Survey {
        unmet: BTreeMap::new(),
        ..survey
    };
    assert_eq!(audit(&quiet), Vec::new());
    Ok(())
}
