use std::error::Error;

use hypha_app::{Arguments, Call, HINT, NEXT, STATUS, Setting, perform, snapshot, work};
use hypha_domain::kinds::Kind;
use hypha_domain::relations::Relation;
use hypha_domain::states::TaskState;
use hypha_domain::statuses::Status;
use hypha_domain::values::{Link, Node};
use hypha_store::{find, write};

use super::leash::goal_with_task;
use super::{Act, driven, order, tables, worker};
use crate::common::{NOW, named, project, seed};

fn start(setting: &Setting) -> Result<(), Box<dyn Error>> {
    driven(
        setting,
        Arguments::default()
            .with("command", "agent {brief}")
            .with("start", true),
    )?;
    Ok(())
}

fn asked(setting: &Setting, to: &str) -> Result<(), Box<dyn Error>> {
    let question = Node {
        recipient: to.to_owned(),
        body: "Buffer, stream or chunk?".to_owned(),
        ..Node::new("q-0001", Kind::Question, "Which parser?")
    };
    seed(setting, question, "b")?;
    seed(setting, Node::new("t-0002", Kind::Task, "Parse lists"), "human")?;
    let site = find(&setting.directory)?;
    write(&site, |ledger| {
        ledger.insert_link(&Link::new("q-0001", Relation::Blocks, "t-0001"))
    })?;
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

fn agenda(setting: &Setting, name: &str, now: i64) -> Result<String, Box<dyn Error>> {
    let call = Call {
        arguments: Arguments::default().with("claim", true),
        ..named(setting, name, now)
    };
    Ok(perform(&NEXT, &call)?)
}

#[test]
fn a_question_to_the_human_calls_no_run_and_holds_back_only_the_task_that_waits_on_it() -> Result<(), Box<dyn Error>> {
    let setting = project("answers-question")?;
    tables(&setting)?;
    asked(&setting, "human")?;
    start(&setting)?;
    let hand = worker(&setting, Act::Leaves);
    work(&setting, &order("a"), &hand)?;
    assert_eq!(hand.role.borrow().as_str(), "work");
    assert!(hand.brief.borrow().contains("t-0002"), "{}", hand.brief.borrow());
    let seen = snapshot(&setting.directory, NOW)?;
    assert_eq!(
        seen.states.get("t-0001"),
        Some(&TaskState::Waits(vec!["q-0001".to_owned()]))
    );
    let idle = worker(&setting, Act::Leaves);
    let said = work(&setting, &order("b"), &idle)?;
    assert!(said.starts_with("nothing for b to do"), "{said}");
    assert_eq!(idle.role.borrow().as_str(), "");
    let human = perform(&STATUS, &named(&setting, "human", NOW))?;
    assert!(human.contains("q-0001 \"Which parser?\" asked by b"), "{human}");
    Ok(())
}

#[test]
fn an_answer_of_the_human_is_in_the_agenda_of_the_next_planning_round_and_in_no_later_one() -> Result<(), Box<dyn Error>>
{
    let setting = project("answers-agenda")?;
    start(&setting)?;
    seed(
        &setting,
        Node {
            criterion: "imports take under a second".to_owned(),
            ..Node::new("g-0001", Kind::Goal, "Cut the import time")
        },
        "human",
    )?;
    answered(&setting, "human")?;
    let hand = worker(&setting, Act::Leaves);
    work(&setting, &order("a"), &hand)?;
    assert_eq!(hand.role.borrow().as_str(), "plan");
    let brief = hand.brief.borrow().clone();
    assert!(
        brief.contains(
            "ANSWERED   q-0001 \"Which parser?\" · answered by human · d-0001 \"Use the streaming parser\" · Stream it; \
             chunking costs more."
        ),
        "{brief}"
    );
    let hint = Arguments::default()
        .with("text", "look at the loader")
        .with("to", "all");
    perform(&HINT, &Call::new(setting.clone(), NOW + 500, 3, hint))?;
    let later = agenda(&setting, "c", NOW + 1_000)?;
    assert!(later.contains("GOALS"), "{later}");
    assert!(!later.contains("ANSWERED"), "{later}");
    Ok(())
}

#[test]
fn an_answer_of_an_agent_is_no_news_to_the_planner() -> Result<(), Box<dyn Error>> {
    let setting = project("answers-agent")?;
    goal_with_task(&setting)?;
    answered(&setting, "b")?;
    let said = agenda(&setting, "c", NOW)?;
    assert!(!said.contains("ANSWERED"), "{said}");
    Ok(())
}

pub(super) fn asking() -> Arguments {
    Arguments::default()
        .with("kind", "question")
        .with("title", "May the agent post guessed codes to the doors?")
        .with("to", "human")
}

#[test]
fn a_question_the_planner_asked_the_human_gets_one_planning_round_to_decide_it_before_the_project_rests()
-> Result<(), Box<dyn Error>> {
    let setting = project("answers-decide")?;
    start(&setting)?;
    let goal = Node {
        criterion: "imports take under a second".to_owned(),
        ..Node::new("g-0001", Kind::Goal, "Cut the import time")
    };
    seed(&setting, goal, "human")?;
    let asks = worker(&setting, Act::Asks);
    work(&setting, &order("a"), &asks)?;
    assert_eq!(asks.role.borrow().as_str(), "plan");
    let decides = worker(&setting, Act::Leaves);
    work(&setting, &order("b"), &decides)?;
    assert_eq!(decides.role.borrow().as_str(), "plan");
    let brief = decides.brief.borrow().clone();
    assert!(
        brief.contains("\"May the agent post guessed codes to the doors?\" asked by a to human"),
        "{brief}"
    );
    assert!(brief.contains("decide it yourself"), "{brief}");
    let rests = worker(&setting, Act::Leaves);
    let said = work(&setting, &order("c"), &rests)?;
    assert!(said.starts_with("nothing for c to do"), "{said}");
    Ok(())
}
