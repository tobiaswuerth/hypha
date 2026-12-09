use std::error::Error;

use hypha_app::{ADD, Arguments, Call, Counted, NEXT, STATUS, perform, tick, work};
use hypha_domain::kinds::Kind;
use hypha_domain::policy::USUAL;
use hypha_domain::relations::Relation;
use hypha_domain::schedule::{Limits, Tick};
use hypha_domain::statuses::Status;
use hypha_domain::values::{Link, Node};
use hypha_store::{find, write};

use super::{Act, driven, order, worker};
use super::{free, kept, lease};
use crate::common::{NOW, claim, named, project, seed};

fn goal(setting: &hypha_app::Setting) -> Result<(), Box<dyn Error>> {
    seed(setting, Node::new("g-0001", Kind::Goal, "Cut the import time"), "human")
}

fn settled(setting: &hypha_app::Setting) -> Result<(), Box<dyn Error>> {
    let done = Node {
        status: Status::Done,
        ..Node::new("t-0001", Kind::Task, "Parse tables")
    };
    seed(setting, done, "human")?;
    let site = find(&setting.directory)?;
    write(&site, |ledger| {
        ledger.insert_link(&Link::new("t-0001", Relation::PartOf, "g-0001"))
    })?;
    Ok(())
}

#[test]
fn with_nothing_ready_the_run_plans_and_says_what_it_added() -> Result<(), Box<dyn Error>> {
    let setting = project("job-plans")?;
    goal(&setting)?;
    let hand = worker(&setting, Act::Plans);
    assert_eq!(
        work(&setting, &order("a"), &hand)?,
        "a ended with exit code 0\na planned: 1 node added, 0 statuses changed\n"
    );
    assert_eq!(hand.role.borrow().as_str(), "plan");
    let said = hand.said.borrow().concat();
    assert!(said.contains("\na plans what comes next\n"), "{said}");
    let brief = hand.brief.borrow().clone();
    assert!(
        brief.contains("\n\nWHAT TO PLAN\nnothing ready: you plan what comes next, the planning lease is yours"),
        "{brief}"
    );
    assert!(brief.contains("g-0001 \"Cut the import time\""), "{brief}");
    assert!(brief.contains("HOW TO END\n"), "{brief}");
    let round = lease(&setting)?.ok_or("the round left no trace")?;
    assert_eq!(round.owner, "a");
    assert!(round.until <= NOW, "the lease is still held until {}", round.until);
    assert_eq!(
        kept(&setting, "")?,
        [["a", "plan", "a ended with exit code 0", "planned"].map(str::to_owned)]
    );
    free(&setting, &hand)
}

#[test]
fn a_round_that_added_nothing_is_not_repeated_until_there_is_news() -> Result<(), Box<dyn Error>> {
    let setting = project("job-plans-nothing")?;
    goal(&setting)?;
    let hand = worker(&setting, Act::Leaves);
    assert_eq!(
        work(&setting, &order("a"), &hand)?,
        "a ended with exit code 1\na added nothing to the plan\n"
    );
    let round = lease(&setting)?.ok_or("the round left no trace")?;
    assert_eq!((round.owner.as_str(), round.until), ("a", NOW));
    let limits = Limits {
        workers: 1,
        runs: 10,
        policy: USUAL,
    };
    assert_eq!(
        tick(&setting, NOW + 1, NOW, &limits, &mut Counted::default())?,
        Tick::Still(1)
    );
    let question = Arguments::default()
        .with("kind", "question")
        .with("title", "Which parser?")
        .with("to", "human");
    let asked = Call {
        arguments: question,
        ..named(&setting, "b", NOW + 2)
    };
    hypha_app::perform(&ADD, &asked)?;
    assert_eq!(
        tick(&setting, NOW + 3, NOW, &limits, &mut Counted::default())?,
        Tick::Start(vec!["a2".to_owned()])
    );
    free(&setting, &hand)
}

fn held(setting: &hypha_app::Setting) -> Result<(), Box<dyn Error>> {
    seed(setting, Node::new("t-0001", Kind::Task, "Parse tables"), "human")?;
    let site = find(&setting.directory)?;
    write(&site, |ledger| {
        ledger.insert_link(&Link::new("t-0001", Relation::PartOf, "g-0001"))
    })?;
    claim(setting, "t-0001", "z", 0, NOW + 900)
}

#[test]
fn after_a_round_that_added_nothing_a_finding_alone_gives_no_run_the_planning_turn() -> Result<(), Box<dyn Error>> {
    let setting = project("job-plans-finding")?;
    goal(&setting)?;
    held(&setting)?;
    let first = worker(&setting, Act::Leaves);
    work(&setting, &order("a"), &first)?;
    assert_eq!(first.role.borrow().as_str(), "plan");
    let found = Node {
        refs: vec!["src/rows.rs#L1".to_owned()],
        ..Node::new("f-0001", Kind::Finding, "Rows load slowly")
    };
    seed(&setting, found, "z")?;
    let said = work(&setting, &order("b"), &worker(&setting, Act::Leaves))?;
    assert!(said.starts_with("nothing for b to do"), "{said}");
    Ok(())
}

#[test]
fn a_round_that_added_work_is_followed_by_another_without_news() -> Result<(), Box<dyn Error>> {
    let setting = project("job-plans-on")?;
    goal(&setting)?;
    let first = worker(&setting, Act::Plans);
    work(&setting, &order("a"), &first)?;
    assert_eq!(first.role.borrow().as_str(), "plan");
    let taking = Call {
        arguments: Arguments::default().with("claim", true),
        ..named(&setting, "z", NOW)
    };
    perform(&NEXT, &taking)?;
    let second = worker(&setting, Act::Leaves);
    work(&setting, &order("b"), &second)?;
    assert_eq!(second.role.borrow().as_str(), "plan");
    let said = work(&setting, &order("c"), &worker(&setting, Act::Leaves))?;
    assert!(said.starts_with("nothing for c to do"), "{said}");
    Ok(())
}

#[test]
fn a_goal_whose_tasks_are_all_settled_is_planned_and_checked_and_a_goal_marked_met_counts_as_a_change()
-> Result<(), Box<dyn Error>> {
    let setting = project("job-checks-a-goal")?;
    goal(&setting)?;
    settled(&setting)?;
    let hand = worker(&setting, Act::Meets);
    assert_eq!(
        work(&setting, &order("a"), &hand)?,
        "a ended with exit code 0\na planned: 0 nodes added, 1 status changed\n"
    );
    assert_eq!(hand.role.borrow().as_str(), "plan");
    let said = hand.said.borrow().concat();
    assert!(said.contains("\na plans what comes next\n"), "{said}");
    let brief = hand.brief.borrow().clone();
    assert!(brief.contains("\n\nWHAT TO PLAN\n"), "{brief}");
    assert!(
        brief.contains(
            "g-0001 \"Cut the import time\" has all its tasks settled: check its criterion, then hypha update g-0001 \
             --status met"
        ),
        "{brief}"
    );
    assert!(
        brief.contains("A goal whose tasks are all SETTLED: check it against its criterion"),
        "{brief}"
    );
    assert_eq!(
        kept(&setting, "")?,
        [["a", "plan", "a ended with exit code 0", "planned"].map(str::to_owned)]
    );
    free(&setting, &hand)
}

#[test]
fn a_settled_goal_a_planning_round_left_unmet_gets_one_more_round_and_then_reaches_the_human()
-> Result<(), Box<dyn Error>> {
    let setting = project("job-unmet")?;
    goal(&setting)?;
    settled(&setting)?;
    driven(
        &setting,
        Arguments::default()
            .with("command", "agent {brief}")
            .with("start", true),
    )?;
    let first = worker(&setting, Act::Leaves);
    work(&setting, &order("a"), &first)?;
    assert_eq!(first.role.borrow().as_str(), "plan");
    assert!(
        !first.brief.borrow().contains("\nUNMET      "),
        "{}",
        first.brief.borrow()
    );
    let once = perform(&STATUS, &named(&setting, "human", NOW))?;
    assert!(!once.contains("left it unmet"), "{once}");
    let second = worker(&setting, Act::Leaves);
    work(&setting, &order("b"), &second)?;
    assert_eq!(second.role.borrow().as_str(), "plan");
    let brief = second.brief.borrow().clone();
    assert!(brief.contains("UNMET      g-0001 \"Cut the import time\""), "{brief}");
    let third = worker(&setting, Act::Leaves);
    let said = work(&setting, &order("c"), &third)?;
    assert!(said.starts_with("nothing for c to do"), "{said}");
    let human = perform(&STATUS, &named(&setting, "human", NOW))?;
    assert!(human.contains("2 planning rounds left it unmet"), "{human}");
    Ok(())
}

#[test]
fn in_a_project_nobody_drives_a_goal_left_unmet_stays_a_settled_goal_for_the_human_to_check()
-> Result<(), Box<dyn Error>> {
    let setting = project("job-unmet-undriven")?;
    goal(&setting)?;
    settled(&setting)?;
    for name in ["a", "b"] {
        let hand = worker(&setting, Act::Leaves);
        work(&setting, &order(name), &hand)?;
        assert_eq!(hand.role.borrow().as_str(), "plan");
    }
    let human = perform(&STATUS, &named(&setting, "human", NOW))?;
    assert!(human.contains("1 of 1 tasks settled; check its criterion"), "{human}");
    assert!(!human.contains("left it unmet"), "{human}");
    Ok(())
}
