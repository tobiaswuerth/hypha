use std::error::Error;

use hypha_app::{ADD, Arguments, Setting, work};
use hypha_domain::kinds::Kind;
use hypha_domain::values::{Job, Node};
use hypha_store::{find, write};

use super::leash::goal_with_task;
use super::{Act, Worker, order, worker};
use crate::common::{NOW, project, seed};
use crate::limited::limited;
use crate::mess::messy;

impl Worker {
    pub fn overviews(&self, name: &str, role: &str) -> Result<u32, String> {
        let summary = Arguments::default()
            .with("kind", "summary")
            .with("title", "The import is not cut yet")
            .with(
                "body",
                "g-0001 open: t-0001 waits for a worker, nothing found yet (g-0001, t-0001)",
            );
        self.does(name, role, &ADD, summary)
    }
}

fn ran(setting: &Setting, runs: i64) -> Result<(), Box<dyn Error>> {
    let site = find(&setting.directory)?;
    for at in 0..runs {
        write(&site, |ledger| {
            let mut job = Job::new("x", "work", "t-0001", NOW - 100 + at);
            job.n = ledger.start_job(&job)?;
            job.ended_at = NOW - 90 + at;
            ledger.end_job(&job)
        })?;
    }
    Ok(())
}

#[test]
fn a_project_that_ran_its_overview_runs_gets_a_tidy_run_for_its_summary_and_later_briefs_name_it()
-> Result<(), Box<dyn Error>> {
    let setting = project("overview-run")?;
    goal_with_task(&setting)?;
    limited(&setting, &["overview=2"])?;
    ran(&setting, 2)?;
    let hand = worker(&setting, Act::Overviews);
    work(&setting, &order("a"), &hand)?;
    assert_eq!(hand.role.borrow().as_str(), "tidy");
    let brief = hand.brief.borrow().clone();
    assert!(
        brief.contains(
            "\n\nWHAT TO TIDY\nthe summary of the whole project is due: 2 runs since the start\n\nPROJECT  write the \
             summary of the whole project, as the PROJECT rule says; the other items wait for the next tidy run\n- \
             g-0001 goal open \"Cut the import time\"\n"
        ),
        "{brief}"
    );
    assert!(
        brief.contains("- PROJECT asks for the summary of the whole project"),
        "{brief}"
    );
    assert!(!brief.contains("THE PROJECT  "), "{brief}");
    let next = worker(&setting, Act::Leaves);
    work(&setting, &order("b"), &next)?;
    assert_eq!(next.role.borrow().as_str(), "work");
    let later = next.brief.borrow().clone();
    assert!(later.contains("\nTHE PROJECT  s-"), "{later}");
    assert!(
        later.contains("\"The import is not cut yet\" sums up the whole project, written "),
        "{later}"
    );
    assert!(
        later.contains("Where it and the graph disagree, the graph holds."),
        "{later}"
    );
    assert!(later.contains(", 0 runs ago: hypha show s-"), "{later}");
    Ok(())
}

#[test]
fn without_an_overview_in_the_policy_no_run_writes_the_summary_of_the_project() -> Result<(), Box<dyn Error>> {
    let setting = project("overview-off")?;
    goal_with_task(&setting)?;
    ran(&setting, 40)?;
    let hand = worker(&setting, Act::Leaves);
    work(&setting, &order("a"), &hand)?;
    assert_ne!(hand.role.borrow().as_str(), "tidy");
    limited(&setting, &["overview=50"])?;
    let again = worker(&setting, Act::Leaves);
    work(&setting, &order("b"), &again)?;
    assert_ne!(again.role.borrow().as_str(), "tidy", "41 runs are fewer than 50");
    Ok(())
}

const PROJECT: &str = "PROJECT  write the summary of the whole project";

fn after_a_change(setting: &Setting, name: &str, act: Act) -> Result<(String, String), Box<dyn Error>> {
    let id = format!("f-01{name}0");
    seed(
        setting,
        Node::new(&id, Kind::Finding, &format!("Run {name} saw the parser")),
        "b",
    )?;
    let hand = worker(setting, act);
    work(setting, &order(name), &hand)?;
    let role = hand.role.borrow().clone();
    let brief = hand.brief.borrow().clone();
    Ok((role, brief))
}

#[test]
fn a_summary_run_that_ends_without_one_waits_its_overview_runs_and_the_other_items_get_a_tidy_run_meanwhile()
-> Result<(), Box<dyn Error>> {
    let setting = project("overview-backoff")?;
    messy(&setting)?;
    limited(&setting, &["overview=2"])?;
    ran(&setting, 2)?;
    let (role, brief) = after_a_change(&setting, "a", Act::Leaves)?;
    assert_eq!(role, "tidy");
    assert!(brief.contains(PROJECT), "{brief}");
    for name in ["b", "c"] {
        let (role, brief) = after_a_change(&setting, name, Act::Leaves)?;
        assert_eq!(role, "tidy", "{name}");
        assert!(brief.contains("\n\nWHAT TO TIDY\n"), "{name}: {brief}");
        assert!(brief.contains("\n\nDUPLICATES  "), "{name}: {brief}");
        assert!(!brief.contains(PROJECT), "{name}: {brief}");
    }
    let (role, brief) = after_a_change(&setting, "d", Act::Leaves)?;
    assert_eq!(role, "tidy");
    assert!(
        brief.contains("\n\nWHAT TO TIDY\nthe summary of the whole project is due: 5 runs since the start\n"),
        "{brief}"
    );
    assert!(brief.contains(PROJECT), "{brief}");
    let (role, brief) = after_a_change(&setting, "e", Act::Leaves)?;
    assert_eq!(role, "tidy");
    assert!(!brief.contains(PROJECT), "{brief}");
    Ok(())
}

#[test]
fn the_entry_counts_the_runs_since_the_summary_also_past_a_summary_run_that_ended_without_one()
-> Result<(), Box<dyn Error>> {
    let setting = project("overview-entry")?;
    goal_with_task(&setting)?;
    limited(&setting, &["overview=2"])?;
    ran(&setting, 2)?;
    let writer = worker(&setting, Act::Overviews);
    work(&setting, &order("a"), &writer)?;
    assert_eq!(writer.role.borrow().as_str(), "tidy");
    ran(&setting, 2)?;
    let (role, brief) = after_a_change(&setting, "b", Act::Leaves)?;
    assert_eq!(role, "tidy");
    assert!(brief.contains("due: 2 runs since the last one\n"), "{brief}");
    let (role, brief) = after_a_change(&setting, "c", Act::Leaves)?;
    assert_eq!(role, "work");
    assert!(brief.contains(", 3 runs ago: hypha show s-"), "{brief}");
    Ok(())
}

#[test]
fn a_due_summary_of_the_project_comes_before_a_planning_round_for_a_goal_without_a_task() -> Result<(), Box<dyn Error>>
{
    let setting = project("overview-before-plan")?;
    let goal = Node {
        criterion: "under 2 s".to_owned(),
        ..Node::new("g-0001", Kind::Goal, "Cut the import time")
    };
    seed(&setting, goal, "human")?;
    limited(&setting, &["overview=2"])?;
    ran(&setting, 2)?;
    let hand = worker(&setting, Act::Leaves);
    work(&setting, &order("a"), &hand)?;
    assert_eq!(hand.role.borrow().as_str(), "tidy");
    assert!(hand.brief.borrow().contains(PROJECT), "{}", hand.brief.borrow());
    let (role, brief) = after_a_change(&setting, "b", Act::Leaves)?;
    assert_eq!(role, "plan", "{brief}");
    Ok(())
}
