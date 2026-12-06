use std::error::Error;

use hypha_app::{ADD, Arguments, Call, Edit, Setting, UPDATE, keep, perform, work};
use hypha_domain::kinds::Kind;
use hypha_domain::relations::Relation;
use hypha_domain::statuses::Status;
use hypha_domain::values::{Link, Node};
use hypha_store::{Filter, find, read, write};

use super::{ADDED, Act, kept, order, task, worker};
use crate::common::{NOW, named, project, seed};

pub(super) fn goal_with_task(setting: &Setting) -> Result<(), Box<dyn Error>> {
    let goal = Node {
        criterion: "imports take under a second".to_owned(),
        body: "The importer reads ten tables from a folder.".to_owned(),
        ..Node::new("g-0001", Kind::Goal, "Cut the import time")
    };
    seed(setting, goal, "human")?;
    seed(setting, Node::new("t-0001", Kind::Task, "Parse tables"), "human")?;
    let site = find(&setting.directory)?;
    write(&site, |ledger| {
        ledger.insert_link(&Link::new("t-0001", Relation::PartOf, "g-0001"))
    })?;
    Ok(())
}

fn minutes(setting: &Setting, role: &str, minutes: &str) -> Result<(), Box<dyn Error>> {
    let edit = Edit {
        name: role.to_owned(),
        model: String::new(),
        arguments: String::new(),
        actions: "show, find, add, conclude".to_owned(),
        minutes: minutes.to_owned(),
        prompt: "Work.".to_owned(),
    };
    keep(&setting.directory, &edit)?;
    Ok(())
}

#[test]
fn a_run_past_its_minutes_is_ended_and_its_task_waits_for_the_planner() -> Result<(), Box<dyn Error>> {
    let setting = project("leash-time")?;
    goal_with_task(&setting)?;
    minutes(&setting, "work", "1")?;
    let hand = worker(&setting, Act::Hangs);
    assert_eq!(
        work(&setting, &order("a"), &hand)?,
        "a ran out of its 1 min: Hypha ended its command and every process it started\na left t-0001 without a \
         result: it is handed back with a checkpoint\n"
    );
    assert!(hand.ended.get());
    assert_eq!(hand.clock.get(), NOW + 60);
    assert!(
        hand.brief.borrow().contains("You have 1 min for this job"),
        "{}",
        hand.brief.borrow()
    );
    let next = worker(&setting, Act::Leaves);
    work(&setting, &order("b"), &next)?;
    assert_eq!(next.role.borrow().as_str(), "plan");
    let brief = next.brief.borrow().clone();
    assert!(brief.contains("\nUNFINISHED  t-0001 \"Parse tables\""), "{brief}");
    assert!(brief.contains("ran out of its 1 min"), "{brief}");
    assert!(
        brief.contains("The importer reads ten tables from a folder."),
        "{brief}"
    );
    Ok(())
}

#[test]
fn a_task_a_planning_round_left_whole_goes_to_a_worker_again() -> Result<(), Box<dyn Error>> {
    let setting = project("leash-whole")?;
    goal_with_task(&setting)?;
    work(&setting, &order("a"), &worker(&setting, Act::Releases))?;
    let planner = worker(&setting, Act::Leaves);
    work(&setting, &order("b"), &planner)?;
    assert_eq!(planner.role.borrow().as_str(), "plan");
    let again = worker(&setting, Act::Leaves);
    work(&setting, &order("c"), &again)?;
    assert_eq!(again.role.borrow().as_str(), "work");
    let brief = again.brief.borrow().clone();
    assert!(brief.contains("YOUR TASK\nclaimed t-0001 with fence 2\n"), "{brief}");
    Ok(())
}

#[test]
fn a_task_a_round_that_checked_a_settled_goal_left_whole_goes_to_a_worker_again() -> Result<(), Box<dyn Error>> {
    let setting = project("leash-rethink")?;
    goal_with_task(&setting)?;
    let stalled = Node {
        criterion: "tables export".to_owned(),
        ..Node::new("g-0002", Kind::Goal, "Export tables")
    };
    seed(&setting, stalled, "human")?;
    let settled = Node {
        status: Status::Done,
        ..Node::new("t-0002", Kind::Task, "Write the exporter")
    };
    seed(&setting, settled, "human")?;
    let site = find(&setting.directory)?;
    write(&site, |ledger| {
        ledger.insert_link(&Link::new("t-0002", Relation::PartOf, "g-0002"))
    })?;
    let first = worker(&setting, Act::Leaves);
    work(&setting, &order("a"), &first)?;
    assert_eq!(first.role.borrow().as_str(), "plan");
    let pushed = worker(&setting, Act::Leaves);
    work(&setting, &order("b"), &pushed)?;
    assert_eq!(pushed.role.borrow().as_str(), "plan");
    let left = worker(&setting, Act::Releases);
    work(&setting, &order("c"), &left)?;
    assert_eq!(left.role.borrow().as_str(), "work");
    let planner = worker(&setting, Act::Leaves);
    work(&setting, &order("d"), &planner)?;
    assert_eq!(planner.role.borrow().as_str(), "plan");
    assert!(
        planner.brief.borrow().contains("\nUNFINISHED  t-0001"),
        "{}",
        planner.brief.borrow()
    );
    let again = worker(&setting, Act::Leaves);
    work(&setting, &order("e"), &again)?;
    assert_eq!(again.role.borrow().as_str(), "work");
    let brief = again.brief.borrow().clone();
    assert!(brief.contains("YOUR TASK\nclaimed t-0001 with fence 2\n"), "{brief}");
    Ok(())
}

#[test]
fn a_part_added_after_the_unfinished_run_is_worked_first_and_then_the_task_again() -> Result<(), Box<dyn Error>> {
    let setting = project("leash-parts")?;
    goal_with_task(&setting)?;
    work(&setting, &order("a"), &worker(&setting, Act::Releases))?;
    let part = Arguments::default()
        .with("kind", "task")
        .with("title", "Parse the header row")
        .with("parent", "t-0001")
        .with("criterion", "the header row parses");
    let added = perform(
        &ADD,
        &Call {
            arguments: part,
            ..named(&setting, "p", NOW + 5)
        },
    )?;
    let id = added.split_whitespace().nth(1).ok_or("no id")?.to_owned();
    let partly = worker(&setting, Act::Concludes);
    assert_eq!(
        work(&setting, &order("b"), &partly)?,
        format!("b ended with exit code 0\nb concluded {id}\n")
    );
    let stated = Filter {
        kind: Some(Kind::Finding),
        status: Some(Status::Stated),
        ..Filter::default()
    };
    let site = find(&setting.directory)?;
    for finding in read(&site, |ledger| ledger.nodes(&stated))? {
        let verified = Arguments::default()
            .with("id", finding.id.as_str())
            .with("status", "verified");
        perform(
            &UPDATE,
            &Call {
                arguments: verified,
                ..named(&setting, "human", NOW + 9)
            },
        )?;
    }
    let whole = worker(&setting, Act::Concludes);
    assert_eq!(
        work(&setting, &order("c"), &whole)?,
        "c ended with exit code 0\nc concluded t-0001\n"
    );
    assert_eq!(task(&setting, "t-0001")?.status, Status::Done);
    Ok(())
}

#[test]
fn a_run_whose_task_another_agent_took_meanwhile_still_settles_without_asking() -> Result<(), Box<dyn Error>> {
    let setting = project("leash-taken")?;
    goal_with_task(&setting)?;
    work(&setting, &order("a"), &worker(&setting, Act::Releases))?;
    let named_task = hypha_app::Order {
        task: Some("t-0001".to_owned()),
        ..order("b")
    };
    assert_eq!(
        work(&setting, &named_task, &worker(&setting, Act::Yields))?,
        "b ended with exit code 0\nb handed t-0001 back\n"
    );
    let jobs = kept(&setting, "t-0001")?;
    let results: Vec<&str> = jobs.iter().map(|[_, _, _, result]| result.as_str()).collect();
    assert_eq!(results, ["returned", "returned"]);
    let held = task(&setting, "t-0001")?;
    assert_eq!(held.claim.map(|claim| claim.owner), Some("z".to_owned()));
    Ok(())
}

#[test]
fn a_task_its_agent_handed_back_goes_to_no_other_worker_until_the_run_has_ended() -> Result<(), Box<dyn Error>> {
    let setting = project("leash-held")?;
    goal_with_task(&setting)?;
    let hand = worker(&setting, Act::HandsBack);
    work(&setting, &order("a"), &hand)?;
    let heard = hand.heard.borrow();
    let [offered] = heard.as_slice() else {
        return Err(format!("not one answer to next: {heard:?}").into());
    };
    assert!(!offered.contains("t-0001"), "{offered}");
    let next = worker(&setting, Act::Leaves);
    work(&setting, &order("c"), &next)?;
    assert_eq!(next.role.borrow().as_str(), "plan");
    Ok(())
}

#[test]
fn every_answer_in_a_run_says_how_much_time_is_left() -> Result<(), Box<dyn Error>> {
    let setting = project("leash-clock")?;
    goal_with_task(&setting)?;
    let hand = worker(&setting, Act::Looks);
    work(&setting, &order("a"), &hand)?;
    let heard = hand.heard.borrow().clone();
    let [early, late] = heard.as_slice() else {
        return Err("two answers expected".into());
    };
    assert!(early.ends_with("TIME LEFT  5 of 5 min\n"), "{early}");
    assert!(
        late.ends_with("TIME LEFT  50 s of 5 min: end now as your brief says, with what you have\n"),
        "{late}"
    );
    let outside = perform(&hypha_app::ORIENT, &named(&setting, "z", NOW))?;
    assert!(!outside.contains("TIME LEFT"), "{outside}");
    Ok(())
}

#[test]
fn a_worker_adds_no_task_and_a_planner_adds_at_most_three_in_one_run() -> Result<(), Box<dyn Error>> {
    let setting = project("leash-tasks")?;
    goal_with_task(&setting)?;
    let doing = worker(&setting, Act::Adds);
    work(&setting, &order("a"), &doing)?;
    assert_eq!(doing.role.borrow().as_str(), "work");
    assert_eq!(doing.refused.borrow().len(), ADDED.len());
    let refusal = doing.refused.borrow().first().cloned().unwrap_or_default();
    assert!(refusal.starts_with("a work run adds no tasks: "), "{refusal}");
    let planning = worker(&setting, Act::Adds);
    work(&setting, &order("b"), &planning)?;
    assert_eq!(planning.role.borrow().as_str(), "plan");
    let refused = planning.refused.borrow().clone();
    assert_eq!(refused.len(), 1, "{refused:?}");
    assert!(
        refused
            .first()
            .is_some_and(|message| message.starts_with("this plan run added 3 tasks")),
        "{refused:?}"
    );
    let by_hand = Arguments::default()
        .with("kind", "task")
        .with("title", "Read the importer's log")
        .with("parent", "g-0001")
        .with("criterion", "the log is read");
    perform(
        &ADD,
        &Call {
            arguments: by_hand,
            ..named(&setting, "human", NOW + 900)
        },
    )?;
    let outside_a_run = Arguments::default()
        .with("kind", "task")
        .with("title", "Write the importer's changelog")
        .with("parent", "g-0001")
        .with("criterion", "the changelog names the importer");
    let role = Setting {
        role: Some("work".to_owned()),
        ..setting.clone()
    };
    let added = perform(
        &ADD,
        &Call {
            arguments: outside_a_run,
            ..named(&role, "z", NOW + 901)
        },
    )?;
    assert!(added.starts_with("added t-"), "{added}");
    assert!(!added.contains("TIME LEFT"), "{added}");
    Ok(())
}
