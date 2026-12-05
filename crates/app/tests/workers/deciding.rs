use std::error::Error;

use hypha_app::{ADD, Arguments, Call, SHOW, Setting, UPDATE, begin, perform, snapshot, work};
use hypha_domain::decisions::MOST_DECISIONS;
use hypha_domain::kinds::Kind;
use hypha_domain::relations::Relation;
use hypha_domain::statuses::Status;
use hypha_domain::values::{Job, Link, Node};
use hypha_store::{find, write};

use super::{Act, Worker, driven, kept, order, task, worker};
use crate::common::{NOW, project, seed};

impl Worker {
    pub fn decides(&self, name: &str, role: &str) -> Result<u32, String> {
        let choice = Arguments::default()
            .with("kind", "decision")
            .with("title", "Use the streaming parser")
            .with(
                "body",
                "Three options: buffer all, stream or chunk; streaming costs least memory",
            )
            .with("link", vec!["answers:q-0001".to_owned()]);
        let made = self.told(name, role, &ADD, choice)?;
        let id = made
            .split(|letter: char| !(letter.is_alphanumeric() || letter == '-'))
            .find(|word| word.starts_with("d-"))
            .ok_or("no decision was made")?;
        self.follows_from(name, role, id)?;
        let first = Arguments::default()
            .with("kind", "goal")
            .with("title", "Name the memory budget")
            .with("criterion", "a note names the budget")
            .with("blocks", vec!["t-0002".to_owned()]);
        self.does(name, role, &ADD, first)
    }

    pub fn defers(&self, name: &str, role: &str) -> Result<u32, String> {
        let shown = self.told(name, role, &SHOW, Arguments::default().with("id", "q-0001"))?;
        let version = shown
            .split_whitespace()
            .find_map(|word| word.strip_prefix('v')?.parse::<i64>().ok())
            .ok_or("no version shown")?;
        let body = Arguments::default().with("id", "q-0001").with("version", version).with(
            "body",
            "Only the human has the licence key; the options are a trial or a purchase",
        );
        self.does(name, role, &UPDATE, body)
    }

    pub fn follows(&self, name: &str, role: &str) -> Result<u32, String> {
        self.follows_from(name, role, "d-0001")
    }

    fn follows_from(&self, name: &str, role: &str, decision: &str) -> Result<u32, String> {
        let following = Arguments::default()
            .with("kind", "task")
            .with("title", "Port the loader to streaming")
            .with("from", vec![decision.to_owned()])
            .with("criterion", "the loader streams its rows");
        self.does(name, role, &ADD, following)
    }
}

fn asked(setting: &Setting, to: &str) -> Result<(), Box<dyn Error>> {
    let question = Node {
        recipient: to.to_owned(),
        body: "Buffer, stream or chunk?".to_owned(),
        ..Node::new("q-0001", Kind::Question, "Which parser?")
    };
    seed(setting, question, "b")?;
    seed(setting, Node::new("t-0001", Kind::Task, "Parse tables"), "human")?;
    seed(setting, Node::new("t-0002", Kind::Task, "Parse lists"), "human")?;
    let site = find(&setting.directory)?;
    write(&site, |ledger| {
        ledger.insert_link(&Link::new("q-0001", Relation::Blocks, "t-0001"))
    })?;
    Ok(())
}

fn driving(setting: &Setting) -> Result<(), Box<dyn Error>> {
    driven(
        setting,
        Arguments::default()
            .with("command", "agent {brief}")
            .with("start", true),
    )?;
    Ok(())
}

fn answered(setting: &Setting, author: &str) -> Result<(), Box<dyn Error>> {
    let question = Node {
        recipient: "human".to_owned(),
        status: Status::Answered,
        ..Node::new("q-0001", Kind::Question, "Which parser?")
    };
    seed(setting, question, "b")?;
    let decision = Node {
        status: Status::Active,
        body: "Stream it; chunking costs more.".to_owned(),
        ..Node::new("d-0001", Kind::Decision, "Use the streaming parser")
    };
    seed(setting, decision, author)?;
    let site = find(&setting.directory)?;
    write(&site, |ledger| {
        ledger.insert_link(&Link::new("d-0001", Relation::Answers, "q-0001"))
    })?;
    Ok(())
}

fn roles(setting: &Setting, act: Act, name: &str) -> Result<(String, Worker), Box<dyn Error>> {
    let hand = worker(setting, act);
    let said = work(setting, &order(name), &hand)?;
    Ok((said, hand))
}

#[test]
fn a_question_to_the_human_is_decided_before_a_ready_task_is_worked() -> Result<(), Box<dyn Error>> {
    let setting = project("decide-run")?;
    driving(&setting)?;
    asked(&setting, "human")?;
    let seen = snapshot(&setting.directory, NOW)?;
    assert_eq!(seen.ready, ["t-0002"]);
    let (said, hand) = roles(&setting, Act::Decides, "a")?;
    assert_eq!(said, "a ended with exit code 0\na decided q-0001\n");
    assert_eq!(hand.role.borrow().as_str(), "decide");
    let heard = hand.said.borrow().concat();
    assert!(heard.contains("\na decides q-0001 \"Which parser?\"\n"), "{heard}");
    let brief = hand.brief.borrow().clone();
    assert!(
        brief.contains("\n\nWHAT TO DECIDE\nq-0001 question open v1 p2 \"Which parser?\"\n"),
        "{brief}"
    );
    assert!(brief.contains("Buffer, stream or chunk?"), "{brief}");
    assert!(brief.contains("blocks t-0001 task open \"Parse tables\""), "{brief}");
    assert!(brief.contains("Nobody answered this question"), "{brief}");
    assert!(
        brief.contains("Your actions in Hypha are show, find, add, update"),
        "{brief}"
    );
    assert_eq!(task(&setting, "q-0001")?.status, Status::Answered);
    let after = snapshot(&setting.directory, NOW)?;
    assert!(after.ready.contains(&"t-0001".to_owned()), "{:?}", after.ready);
    assert!(!after.ready.contains(&"t-0002".to_owned()), "{:?}", after.ready);
    let goal_blocks = after
        .links
        .iter()
        .any(|link| link.relation == Relation::Blocks && link.target == "t-0002");
    assert!(goal_blocks);
    assert!(
        after
            .nodes
            .iter()
            .any(|node| node.kind == Kind::Task && node.title == "Port the loader to streaming")
    );
    assert_eq!(
        kept(&setting, "q-0001")?,
        [["a", "decide", "a ended with exit code 0", "decided"].map(str::to_owned)]
    );
    Ok(())
}

#[test]
fn a_finding_to_review_comes_before_a_question_to_decide() -> Result<(), Box<dyn Error>> {
    let setting = project("decide-after-review")?;
    driving(&setting)?;
    asked(&setting, "human")?;
    let done = Node {
        status: Status::Done,
        criterion: "tables parse".to_owned(),
        ..Node::new("t-0009", Kind::Task, "Parse rows")
    };
    seed(&setting, done, "human")?;
    let finding = Node {
        refs: vec!["src/tables.rs#L1".to_owned()],
        ..Node::new("f-0001", Kind::Finding, "Tables parse")
    };
    seed(&setting, finding, "c")?;
    let site = find(&setting.directory)?;
    write(&site, |ledger| {
        ledger.insert_link(&Link::new("f-0001", Relation::DerivedFrom, "t-0009"))
    })?;
    let (_, first) = roles(&setting, Act::Verifies, "a")?;
    assert_eq!(first.role.borrow().as_str(), "review");
    let (_, second) = roles(&setting, Act::Decides, "b")?;
    assert_eq!(second.role.borrow().as_str(), "decide");
    Ok(())
}

#[test]
fn a_question_left_open_is_taken_up_once_more_and_then_is_the_humans() -> Result<(), Box<dyn Error>> {
    assert_eq!(MOST_DECISIONS, 2);
    let setting = project("decide-defer")?;
    driving(&setting)?;
    asked(&setting, "all")?;
    let (said, _) = roles(&setting, Act::Defers, "a")?;
    assert_eq!(said, "a ended with exit code 0\na left q-0001 to the human\n");
    let (_, second) = roles(&setting, Act::Defers, "b")?;
    assert_eq!(second.role.borrow().as_str(), "decide");
    let third = worker(&setting, Act::Leaves);
    work(&setting, &order("c"), &third)?;
    assert_eq!(third.role.borrow().as_str(), "work");
    let seen = snapshot(&setting.directory, NOW)?;
    let [asking] = seen.deciding.as_slice() else {
        return Err(format!("not one question awaits: {:?}", seen.deciding).into());
    };
    assert_eq!(
        (asking.question.as_str(), asking.runs, asking.most, asking.yours),
        ("q-0001", 2, 2, false)
    );
    let left = task(&setting, "q-0001")?;
    assert_eq!(left.status, Status::Open);
    assert!(
        left.body.starts_with("Only the human has the licence key"),
        "{}",
        left.body
    );
    let results: Vec<String> = kept(&setting, "q-0001")?
        .into_iter()
        .map(|[name, profile, _, result]| format!("{name} {profile} {result}"))
        .collect();
    assert_eq!(results, ["a decide left", "b decide left"]);
    Ok(())
}

#[test]
fn a_question_the_human_leaves_to_the_deciders_gets_one_more_run_that_must_choose() -> Result<(), Box<dyn Error>> {
    let setting = project("decide-yours")?;
    driving(&setting)?;
    asked(&setting, "human")?;
    roles(&setting, Act::Defers, "a")?;
    roles(&setting, Act::Defers, "b")?;
    let leave = Arguments::default()
        .with("id", "q-0001")
        .with("to", "all")
        .with("tags", vec!["yours".to_owned()]);
    perform(&UPDATE, &Call::new(setting.clone(), NOW, 4, leave))?;
    let (said, hand) = roles(&setting, Act::Decides, "c")?;
    assert_eq!(said, "c ended with exit code 0\nc decided q-0001\n");
    assert_eq!(hand.role.borrow().as_str(), "decide");
    let brief = hand.brief.borrow().clone();
    assert!(
        brief.contains("The human left this question to you: choose, and do not leave it open."),
        "{brief}"
    );
    assert_eq!(task(&setting, "q-0001")?.status, Status::Answered);
    Ok(())
}

#[test]
fn a_question_left_to_the_deciders_that_stays_open_is_not_taken_a_fourth_time() -> Result<(), Box<dyn Error>> {
    let setting = project("decide-yours-left")?;
    driving(&setting)?;
    asked(&setting, "human")?;
    let leave = Arguments::default()
        .with("id", "q-0001")
        .with("to", "all")
        .with("tags", vec!["yours".to_owned()]);
    perform(&UPDATE, &Call::new(setting.clone(), NOW, 4, leave))?;
    for name in ["a", "b", "c"] {
        let (_, hand) = roles(&setting, Act::Defers, name)?;
        assert_eq!(hand.role.borrow().as_str(), "decide", "{name}");
    }
    let fourth = worker(&setting, Act::Leaves);
    work(&setting, &order("d"), &fourth)?;
    assert_eq!(fourth.role.borrow().as_str(), "work");
    let seen = snapshot(&setting.directory, NOW)?;
    let [asking] = seen.deciding.as_slice() else {
        return Err(format!("not one question awaits: {:?}", seen.deciding).into());
    };
    assert_eq!((asking.runs, asking.most, asking.yours), (3, 3, true));
    Ok(())
}

#[test]
fn an_answer_of_the_human_is_turned_into_work_by_one_run() -> Result<(), Box<dyn Error>> {
    let setting = project("decide-follow")?;
    driving(&setting)?;
    answered(&setting, "human")?;
    let (said, hand) = roles(&setting, Act::Follows, "a")?;
    assert_eq!(said, "a ended with exit code 0\na decided q-0001\n");
    assert_eq!(hand.role.borrow().as_str(), "decide");
    let brief = hand.brief.borrow().clone();
    assert!(
        brief.contains(
            "The human answered it with d-0001 decision active \"Use the streaming parser\": do not decide again, \
             turn the answer into work.\nStream it; chunking costs more."
        ),
        "{brief}"
    );
    let (_, again) = roles(&setting, Act::Leaves, "b")?;
    assert_eq!(again.role.borrow().as_str(), "work");
    Ok(())
}

#[test]
fn an_answer_of_an_agent_calls_for_no_run() -> Result<(), Box<dyn Error>> {
    let setting = project("decide-agent-answer")?;
    driving(&setting)?;
    answered(&setting, "b")?;
    let (said, hand) = roles(&setting, Act::Follows, "a")?;
    assert!(said.starts_with("nothing for a to do\n"), "{said}");
    assert_eq!(hand.role.borrow().as_str(), "");
    Ok(())
}

#[test]
fn a_project_nobody_drives_leaves_its_questions_to_the_human() -> Result<(), Box<dyn Error>> {
    let setting = project("decide-undriven")?;
    asked(&setting, "human")?;
    let (_, hand) = roles(&setting, Act::Leaves, "a")?;
    assert_eq!(hand.role.borrow().as_str(), "work");
    Ok(())
}

#[test]
fn a_question_to_one_named_agent_is_left_to_that_agent() -> Result<(), Box<dyn Error>> {
    let setting = project("decide-named")?;
    driving(&setting)?;
    asked(&setting, "b")?;
    let (_, hand) = roles(&setting, Act::Leaves, "a")?;
    assert_eq!(hand.role.borrow().as_str(), "work");
    assert_eq!(snapshot(&setting.directory, NOW)?.deciding.len(), 0);
    Ok(())
}

#[test]
fn a_live_decide_run_holds_another_back() -> Result<(), Box<dyn Error>> {
    let setting = project("decide-alone")?;
    driving(&setting)?;
    asked(&setting, "human")?;
    begin(&setting, "b", "agent", NOW)?;
    let site = find(&setting.directory)?;
    write(&site, |ledger| {
        ledger.start_job(&Job::new("b", "decide", "q-0001", NOW))
    })?;
    let (_, hand) = roles(&setting, Act::Leaves, "a")?;
    assert_eq!(hand.role.borrow().as_str(), "work");
    Ok(())
}

#[test]
fn a_run_that_never_calls_hypha_is_silent_and_counts_as_one_that_left_the_question_open() -> Result<(), Box<dyn Error>>
{
    let setting = project("decide-silent")?;
    driving(&setting)?;
    asked(&setting, "human")?;
    let (said, hand) = roles(&setting, Act::Mute, "a")?;
    assert_eq!(hand.role.borrow().as_str(), "decide");
    assert!(said.contains("a never called Hypha"), "{said}");
    let seen = snapshot(&setting.directory, NOW)?;
    let [asking] = seen.deciding.as_slice() else {
        return Err(format!("not one question awaits: {:?}", seen.deciding).into());
    };
    assert_eq!(asking.runs, 1);
    Ok(())
}
