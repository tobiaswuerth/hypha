use std::error::Error;

use hypha_app::{Arguments, Call, Setting, UPDATE, perform, snapshot, work};
use hypha_domain::audit::Trouble;
use hypha_domain::drive::{ON, YES};
use hypha_domain::kinds::Kind;
use hypha_domain::relations::Relation;
use hypha_domain::statuses::Status;
use hypha_domain::values::{HUMAN, Link, Node};
use hypha_store::{find, write};

use super::{Act, Worker, kept, order, task, worker};
use crate::common::{NOW, named, project, seed};
use crate::limited::limited;

const CAUSE: &str = "f-0002 was retracted: the header is not fixed";

impl Worker {
    pub fn clears(&self, name: &str, role: &str) -> Result<u32, String> {
        let reviewed = Arguments::default().with("id", "f-0001").with("reviewed", true);
        self.does(name, role, &UPDATE, reviewed)
    }
}

fn finding(id: &str, title: &str) -> Node {
    Node {
        refs: vec!["src/tables.rs#L1".to_owned()],
        ..Node::new(id, Kind::Finding, title)
    }
}

fn marked(setting: &Setting) -> Result<(), Box<dyn Error>> {
    seed(setting, finding("f-0002", "The header is fixed"), "c")?;
    seed(setting, finding("f-0001", "Tables parse"), "c")?;
    let site = find(&setting.directory)?;
    write(&site, |ledger| {
        ledger.insert_link(&Link::new("f-0001", Relation::DerivedFrom, "f-0002"))
    })?;
    let retraction = Arguments::default()
        .with("id", "f-0002")
        .with("status", "retracted")
        .with("reason", "the header is not fixed");
    let call = Call {
        arguments: retraction,
        ..named(setting, HUMAN, NOW)
    };
    perform(&UPDATE, &call)?;
    Ok(())
}

fn driven_and_marked(name: &str) -> Result<Setting, Box<dyn Error>> {
    let setting = project(name)?;
    marked(&setting)?;
    write(&find(&setting.directory)?, |ledger| ledger.set(ON, YES))?;
    limited(&setting, &["tidy_at=1"])?;
    Ok(setting)
}

fn shown(setting: &Setting) -> Result<Vec<(String, bool)>, Box<dyn Error>> {
    let concerns = snapshot(&setting.directory, NOW)?.concerns;
    Ok(concerns
        .into_iter()
        .filter(|concern| concern.trouble == Trouble::Marked)
        .map(|concern| (concern.subject, concern.asking))
        .collect())
}

fn subject() -> String {
    format!("f-0001 finding stated \"Tables parse\" · {CAUSE}")
}

#[test]
fn a_marked_node_is_an_item_of_the_tidy_run_and_its_cleared_mark_settles_the_run() -> Result<(), Box<dyn Error>> {
    let setting = driven_and_marked("marks-cleared")?;
    assert_eq!(shown(&setting)?, [(subject(), false)]);
    let hand = worker(&setting, Act::Clears);
    assert_eq!(
        work(&setting, &order("a"), &hand)?,
        "a ended with exit code 0\na tidied: 1 node retired\n"
    );
    assert_eq!(hand.role.borrow().as_str(), "tidy");
    let brief = hand.brief.borrow().clone();
    assert!(brief.contains("\n\nWHAT TO TIDY\n1 item to tidy\n"), "{brief}");
    assert!(
        brief.contains(&format!(
            "MARKED  nodes that rest on something that changed: read what it rests on, then settle the mark\n- {}\n",
            subject()
        )),
        "{brief}"
    );
    assert!(
        brief.contains("A MARKED node rests on something that changed."),
        "{brief}"
    );
    assert!(!task(&setting, "f-0001")?.review);
    assert_eq!(
        kept(&setting, "")?,
        [["a", "tidy", "a ended with exit code 0", "tidied"].map(str::to_owned)]
    );
    assert_eq!(shown(&setting)?, Vec::<(String, bool)>::new());
    Ok(())
}

#[test]
fn a_retracted_marked_node_counts_as_tidied_too() -> Result<(), Box<dyn Error>> {
    let setting = driven_and_marked("marks-retracted")?;
    let hand = worker(&setting, Act::Retracts);
    assert_eq!(
        work(&setting, &order("a"), &hand)?,
        "a ended with exit code 0\na tidied: 1 node retired\n"
    );
    assert_eq!(hand.role.borrow().as_str(), "tidy");
    assert_eq!(task(&setting, "f-0001")?.status, Status::Retracted);
    Ok(())
}

#[test]
fn a_mark_the_tidy_run_could_not_settle_stays_and_never_asks_the_human_while_the_project_is_driven()
-> Result<(), Box<dyn Error>> {
    let setting = driven_and_marked("marks-left")?;
    let hand = worker(&setting, Act::Leaves);
    assert_eq!(
        work(&setting, &order("a"), &hand)?,
        "a ended with exit code 1\na retired no node\n"
    );
    assert_eq!(hand.role.borrow().as_str(), "tidy");
    assert!(task(&setting, "f-0001")?.review);
    assert_eq!(shown(&setting)?, [(subject(), false)]);
    let again = worker(&setting, Act::Leaves);
    let said = work(&setting, &order("b"), &again)?;
    assert!(said.starts_with("nothing for b to do\n"), "{said}");
    assert_eq!(again.role.borrow().as_str(), "");
    Ok(())
}

#[test]
fn a_mark_in_a_project_nobody_drives_asks_the_human_at_once() -> Result<(), Box<dyn Error>> {
    let setting = project("marks-undriven")?;
    marked(&setting)?;
    assert_eq!(shown(&setting)?, [(subject(), true)]);
    Ok(())
}

#[test]
fn a_mark_made_again_after_a_tidy_run_changed_the_graph_calls_the_next_one() -> Result<(), Box<dyn Error>> {
    let setting = driven_and_marked("marks-again")?;
    work(&setting, &order("a"), &worker(&setting, Act::Leaves))?;
    seed(&setting, finding("f-0003", "The rows are complete"), "c")?;
    let site = find(&setting.directory)?;
    write(&site, |ledger| {
        ledger.insert_link(&Link::new("f-0001", Relation::DerivedFrom, "f-0003"))
    })?;
    let retraction = Arguments::default()
        .with("id", "f-0003")
        .with("status", "retracted")
        .with("reason", "rows went missing");
    let call = Call {
        arguments: retraction,
        ..named(&setting, HUMAN, NOW)
    };
    perform(&UPDATE, &call)?;
    let hand = worker(&setting, Act::Clears);
    assert_eq!(
        work(&setting, &order("c"), &hand)?,
        "c ended with exit code 0\nc tidied: 1 node retired\n"
    );
    assert_eq!(hand.role.borrow().as_str(), "tidy");
    assert!(!task(&setting, "f-0001")?.review);
    Ok(())
}
