mod common;

use std::collections::BTreeMap;
use std::error::Error;

use common::{NOW, claim, named, project, seed};
use hypha_app::{Arguments, Call, POLICY, Setting, UPDATE, begin, perform, snapshot};
use hypha_domain::decisions::YOURS;
use hypha_domain::drive::{ON, YES};
use hypha_domain::kinds::Kind;
use hypha_domain::profiles::DECIDE;
use hypha_domain::relations::Relation;
use hypha_domain::states::TaskState;
use hypha_domain::statuses::Status;
use hypha_domain::values::{EVERYONE, HUMAN, Job, Link, Node};
use hypha_store::{find, write};

fn stated(setting: &Setting) -> Result<BTreeMap<String, TaskState>, Box<dyn Error>> {
    Ok(snapshot(&setting.directory, NOW)?.states)
}

fn task(id: &str, status: Status) -> Node {
    Node {
        status,
        ..Node::new(id, Kind::Task, "Parse tables")
    }
}

fn linked(setting: &Setting, links: &[(&str, Relation, &str)]) -> Result<(), Box<dyn Error>> {
    let site = find(&setting.directory)?;
    write(&site, |ledger| {
        links.iter().try_for_each(|(source, relation, target)| {
            ledger.insert_link(&Link::new(source, *relation, target)).map(|_| ())
        })
    })?;
    Ok(())
}

fn ran(setting: &Setting, name: &str, task: &str, result: Option<&str>) -> Result<(), Box<dyn Error>> {
    let site = find(&setting.directory)?;
    write(&site, |ledger| {
        let n = ledger.start_job(&Job::new(name, "work", task, NOW))?;
        let Some(result) = result else {
            return Ok(());
        };
        let ended = Job {
            n,
            ended_at: NOW + 1,
            result: result.to_owned(),
            ..Job::new(name, "work", task, NOW)
        };
        ledger.end_job(&ended).map(|_| ())
    })?;
    Ok(())
}

fn reviewed(setting: &Setting, task: &str) -> Result<(), Box<dyn Error>> {
    let site = find(&setting.directory)?;
    write(&site, |ledger| {
        let n = ledger.start_job(&Job::new("r", "review", task, NOW))?;
        let ended = Job {
            n,
            ended_at: NOW + 1,
            result: "unreviewed".to_owned(),
            ..Job::new("r", "review", task, NOW)
        };
        ledger.end_job(&ended).map(|_| ())
    })?;
    Ok(())
}

#[test]
fn the_snapshot_names_one_state_for_each_task_with_its_reason() -> Result<(), Box<dyn Error>> {
    let setting = project("states")?;
    let human = |id: &str, kind: Kind| Node {
        recipient: HUMAN.to_owned(),
        ..Node::new(id, kind, "Which parser?")
    };
    let nodes = [
        task("t-0001", Status::Open),
        task("t-0002", Status::Open),
        task("t-0003", Status::Open),
        task("t-0004", Status::Open),
        task("t-0005", Status::Open),
        task("t-0006", Status::Open),
        task("t-0007", Status::Open),
        task("t-0008", Status::Later),
        task("t-0009", Status::Open),
        task("t-0010", Status::Done),
        task("t-0011", Status::Done),
        task("t-0012", Status::Dropped),
        task("t-0013", Status::Open),
        task("t-0014", Status::Open),
        human("q-0001", Kind::Question),
        Node {
            status: Status::Met,
            ..Node::new("g-0001", Kind::Goal, "Tables load")
        },
        Node {
            status: Status::Later,
            ..Node::new("g-0002", Kind::Goal, "Tables export")
        },
        Node::new("f-0001", Kind::Finding, "Tables need lines"),
    ];
    for node in nodes {
        seed(&setting, node, "human")?;
    }
    linked(
        &setting,
        &[
            ("t-0001", Relation::Blocks, "t-0004"),
            ("q-0001", Relation::Blocks, "t-0005"),
            ("t-0007", Relation::PartOf, "g-0001"),
            ("t-0009", Relation::PartOf, "g-0002"),
            ("f-0001", Relation::DerivedFrom, "t-0010"),
            ("t-0014", Relation::PartOf, "t-0013"),
        ],
    )?;
    claim(&setting, "t-0002", "b", 0, NOW + 900)?;
    begin(&setting, "a1", "agent", NOW)?;
    ran(&setting, "a1", "t-0003", None)?;
    ran(&setting, "a2", "t-0006", Some("returned"))?;
    let names = |states: &BTreeMap<String, TaskState>| {
        states
            .iter()
            .map(|(id, state)| (id.clone(), state.clone()))
            .collect::<Vec<(String, TaskState)>>()
    };
    let expected = [
        ("t-0001", TaskState::Ready),
        ("t-0002", TaskState::Running("b".to_owned())),
        ("t-0003", TaskState::Running("a1".to_owned())),
        ("t-0004", TaskState::Waits(vec!["t-0001".to_owned()])),
        ("t-0005", TaskState::Stuck("q-0001".to_owned())),
        ("t-0006", TaskState::Planning),
        ("t-0007", TaskState::Moot),
        ("t-0008", TaskState::Later),
        ("t-0009", TaskState::Later),
        ("t-0010", TaskState::Review(1)),
        ("t-0011", TaskState::Done),
        ("t-0012", TaskState::Dropped),
        ("t-0013", TaskState::Waits(vec!["t-0014".to_owned()])),
        ("t-0014", TaskState::Ready),
    ]
    .map(|(id, state)| (id.to_owned(), state));
    assert_eq!(names(&stated(&setting)?), expected);
    Ok(())
}

#[test]
fn a_task_leaves_review_once_two_reviews_left_its_finding_open_or_it_is_verified() -> Result<(), Box<dyn Error>> {
    let setting = project("states-review")?;
    seed(&setting, task("t-0001", Status::Done), "human")?;
    seed(
        &setting,
        Node::new("f-0001", Kind::Finding, "Tables need lines"),
        "human",
    )?;
    let evidenced = Node {
        refs: vec!["src/rules.rs".to_owned()],
        ..Node::new("f-0002", Kind::Finding, "Tables need rules")
    };
    seed(&setting, evidenced, "human")?;
    linked(
        &setting,
        &[
            ("f-0001", Relation::DerivedFrom, "t-0001"),
            ("f-0002", Relation::DerivedFrom, "t-0001"),
        ],
    )?;
    assert_eq!(stated(&setting)?.get("t-0001"), Some(&TaskState::Review(2)));
    let verifying = Call {
        arguments: Arguments::default().with("id", "f-0002").with("status", "verified"),
        ..named(&setting, "r", NOW)
    };
    perform(&UPDATE, &verifying)?;
    assert_eq!(stated(&setting)?.get("t-0001"), Some(&TaskState::Review(1)));
    reviewed(&setting, "t-0001")?;
    assert_eq!(stated(&setting)?.get("t-0001"), Some(&TaskState::Review(1)));
    reviewed(&setting, "t-0001")?;
    assert_eq!(stated(&setting)?.get("t-0001"), Some(&TaskState::Done));
    Ok(())
}

fn decided(setting: &Setting, question: &str) -> Result<(), Box<dyn Error>> {
    let site = find(&setting.directory)?;
    write(&site, |ledger| {
        let n = ledger.start_job(&Job::new("d", DECIDE.name, question, NOW))?;
        let ended = Job {
            n,
            ended_at: NOW + 1,
            result: "left".to_owned(),
            ..Job::new("d", DECIDE.name, question, NOW)
        };
        ledger.end_job(&ended).map(|_| ())
    })?;
    Ok(())
}

fn driven(setting: &Setting) -> Result<(), Box<dyn Error>> {
    let site = find(&setting.directory)?;
    write(&site, |ledger| ledger.set(ON, YES))?;
    Ok(())
}

fn asked(setting: &Setting, to: &str, tags: &[&str]) -> Result<(), Box<dyn Error>> {
    seed(setting, task("t-0001", Status::Open), "human")?;
    let question = Node {
        recipient: to.to_owned(),
        tags: tags.iter().map(|tag| (*tag).to_owned()).collect(),
        ..Node::new("q-0001", Kind::Question, "Which parser?")
    };
    seed(setting, question, "human")?;
    linked(setting, &[("q-0001", Relation::Blocks, "t-0001")])
}

fn of_the_task(setting: &Setting) -> Result<Option<TaskState>, Box<dyn Error>> {
    Ok(stated(setting)?.get("t-0001").cloned())
}

#[test]
fn a_question_blocks_as_stuck_only_once_it_reaches_the_human_as_needs_you_decides() -> Result<(), Box<dyn Error>> {
    let waits = Some(TaskState::Waits(vec!["q-0001".to_owned()]));
    let stuck = Some(TaskState::Stuck("q-0001".to_owned()));
    let setting = project("states-asked")?;
    asked(&setting, HUMAN, &[])?;
    assert_eq!(of_the_task(&setting)?, stuck, "a project nobody drives asks at once");
    driven(&setting)?;
    assert_eq!(of_the_task(&setting)?, waits, "no decide run yet");
    decided(&setting, "q-0001")?;
    assert_eq!(of_the_task(&setting)?, waits, "one decide run left it open");
    decided(&setting, "q-0001")?;
    assert_eq!(of_the_task(&setting)?, stuck, "two decide runs left it open");
    Ok(())
}

#[test]
fn a_question_left_to_the_deciders_needs_a_third_run_and_one_to_all_asks_only_while_driven()
-> Result<(), Box<dyn Error>> {
    let waits = Some(TaskState::Waits(vec!["q-0001".to_owned()]));
    let stuck = Some(TaskState::Stuck("q-0001".to_owned()));
    let yours = project("states-yours")?;
    asked(&yours, HUMAN, &[YOURS])?;
    driven(&yours)?;
    decided(&yours, "q-0001")?;
    decided(&yours, "q-0001")?;
    assert_eq!(of_the_task(&yours)?, waits);
    decided(&yours, "q-0001")?;
    assert_eq!(of_the_task(&yours)?, stuck);
    let everyone = project("states-all")?;
    asked(&everyone, EVERYONE, &[])?;
    assert_eq!(
        of_the_task(&everyone)?,
        waits,
        "a question to all is no one's while nobody drives"
    );
    driven(&everyone)?;
    decided(&everyone, "q-0001")?;
    decided(&everyone, "q-0001")?;
    assert_eq!(of_the_task(&everyone)?, stuck);
    Ok(())
}

fn limited(setting: &Setting, item: &str) -> Result<(), Box<dyn Error>> {
    let arguments = Arguments::default().with("set", vec![item.to_owned()]);
    perform(&POLICY, &Call::new(setting.clone(), NOW, 3, arguments))?;
    Ok(())
}

#[test]
fn a_project_that_allows_three_reviews_keeps_a_task_in_review_until_the_third_left_its_finding_open()
-> Result<(), Box<dyn Error>> {
    let setting = project("states-review-three")?;
    seed(&setting, task("t-0001", Status::Done), "human")?;
    let evidenced = Node {
        refs: vec!["src/rules.rs".to_owned()],
        ..Node::new("f-0001", Kind::Finding, "Tables need rules")
    };
    seed(&setting, evidenced, "human")?;
    linked(&setting, &[("f-0001", Relation::DerivedFrom, "t-0001")])?;
    limited(&setting, "reviews=3")?;
    for _ in 0..2 {
        reviewed(&setting, "t-0001")?;
    }
    assert_eq!(stated(&setting)?.get("t-0001"), Some(&TaskState::Review(1)));
    reviewed(&setting, "t-0001")?;
    assert_eq!(stated(&setting)?.get("t-0001"), Some(&TaskState::Done));
    Ok(())
}

#[test]
fn a_project_that_allows_one_decide_run_asks_the_human_after_the_first() -> Result<(), Box<dyn Error>> {
    let setting = project("states-decisions-one")?;
    asked(&setting, HUMAN, &[])?;
    driven(&setting)?;
    limited(&setting, "decisions=1")?;
    assert_eq!(
        of_the_task(&setting)?,
        Some(TaskState::Waits(vec!["q-0001".to_owned()]))
    );
    decided(&setting, "q-0001")?;
    assert_eq!(of_the_task(&setting)?, Some(TaskState::Stuck("q-0001".to_owned())));
    Ok(())
}
