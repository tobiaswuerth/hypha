use std::error::Error;

use hypha_app::{ADD, Arguments, Setting, work};
use hypha_domain::values::Job;
use hypha_store::{find, write};

use super::leash::goal_with_task;
use super::{Act, Worker, order, worker};
use crate::common::{NOW, project};
use crate::limited::limited;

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
