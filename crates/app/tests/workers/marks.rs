use std::error::Error;

use hypha_app::{Arguments, Call, Setting, UPDATE, perform, snapshot, work};
use hypha_domain::audit::Trouble;
use hypha_domain::drive::{ON, YES};
use hypha_domain::kinds::Kind;
use hypha_domain::relations::Relation;
use hypha_domain::statuses::Status;
use hypha_domain::values::{HUMAN, Link, Node};
use hypha_store::{find, write};

use super::{Act, Worker, kept, order, tables, task, worker};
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
    tables(setting)?;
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
    Ok(setting)
}

fn shown(setting: &Setting) -> Result<Vec<String>, Box<dyn Error>> {
    let concerns = snapshot(&setting.directory, NOW)?.concerns;
    Ok(concerns
        .into_iter()
        .filter(|concern| concern.trouble == Trouble::Marked)
        .map(|concern| concern.subject)
        .collect())
}

#[test]
fn a_marked_node_is_reviewed_in_a_driven_project_before_a_ready_task_and_its_cleared_mark_settles_the_run()
-> Result<(), Box<dyn Error>> {
    let setting = driven_and_marked("marks-cleared")?;
    assert_eq!(shown(&setting)?, Vec::<String>::new());
    let hand = worker(&setting, Act::Clears);
    assert_eq!(
        work(&setting, &order("a"), &hand)?,
        "a ended with exit code 0\na cleared the mark of f-0001\n"
    );
    assert_eq!(hand.role.borrow().as_str(), "review");
    let said = hand.said.borrow().concat();
    assert!(said.contains("\na reviews f-0001 \"Tables parse\"\n"), "{said}");
    let brief = hand.brief.borrow().clone();
    assert!(
        brief.contains(&format!(
            "\n\nWHAT TO REVIEW\nf-0001 \"Tables parse\" is marked for review: {CAUSE}.\nWhat it rests on changed"
        )),
        "{brief}"
    );
    assert!(brief.contains("f-0001 finding stated v"), "{brief}");
    assert!(brief.contains("hypha update <id> --reviewed"), "{brief}");
    assert!(!task(&setting, "f-0001")?.review);
    assert_eq!(task(&setting, "t-0001")?.claim, None);
    assert_eq!(
        kept(&setting, "f-0001")?,
        [["a", "review", "a ended with exit code 0", "reviewed"].map(str::to_owned)]
    );
    assert_eq!(shown(&setting)?, Vec::<String>::new());
    let next = worker(&setting, Act::Concludes);
    work(&setting, &order("b"), &next)?;
    assert_eq!(next.role.borrow().as_str(), "work");
    Ok(())
}

#[test]
fn a_retracted_marked_node_counts_as_reviewed_too() -> Result<(), Box<dyn Error>> {
    let setting = driven_and_marked("marks-retracted")?;
    let hand = worker(&setting, Act::Retracts);
    assert_eq!(
        work(&setting, &order("a"), &hand)?,
        "a ended with exit code 0\na cleared the mark of f-0001\n"
    );
    assert_eq!(hand.role.borrow().as_str(), "review");
    assert_eq!(task(&setting, "f-0001")?.status, Status::Retracted);
    assert_eq!(
        kept(&setting, "f-0001")?,
        [["a", "review", "a ended with exit code 0", "reviewed"].map(str::to_owned)]
    );
    Ok(())
}

#[test]
fn a_node_that_review_runs_left_marked_reaches_the_human_once_as_many_runs_as_the_policy_allows_did()
-> Result<(), Box<dyn Error>> {
    for most in [1_usize, 2, 3] {
        let setting = driven_and_marked(&format!("marks-left-{most}"))?;
        let item = format!("reviews={most}");
        limited(&setting, &[item.as_str()])?;
        for _ in 0..most {
            assert_eq!(shown(&setting)?, Vec::<String>::new());
            let hand = worker(&setting, Act::Leaves);
            assert_eq!(
                work(&setting, &order("a"), &hand)?,
                "a ended with exit code 1\na left f-0001 marked\n"
            );
            assert_eq!(hand.role.borrow().as_str(), "review");
        }
        assert!(task(&setting, "f-0001")?.review);
        let next = worker(&setting, Act::Concludes);
        work(&setting, &order("b"), &next)?;
        assert_eq!(next.role.borrow().as_str(), "work");
        let unreviewed = ["a", "review", "a ended with exit code 1", "unreviewed"].map(str::to_owned);
        assert_eq!(kept(&setting, "f-0001")?, vec![unreviewed; most]);
        assert_eq!(
            shown(&setting)?,
            [format!(
                "f-0001 finding stated \"Tables parse\" · {CAUSE} · {most} reviews left it marked"
            )]
        );
    }
    Ok(())
}

#[test]
fn a_project_that_allows_no_review_gives_the_human_a_mark_at_once() -> Result<(), Box<dyn Error>> {
    let setting = driven_and_marked("marks-no-review")?;
    limited(&setting, &["reviews=0"])?;
    let hand = worker(&setting, Act::Concludes);
    work(&setting, &order("a"), &hand)?;
    assert_eq!(hand.role.borrow().as_str(), "work");
    assert_eq!(
        shown(&setting)?,
        [format!(
            "f-0001 finding stated \"Tables parse\" · {CAUSE} · 0 reviews left it marked"
        )]
    );
    Ok(())
}

#[test]
fn a_mark_in_a_project_nobody_drives_is_nobodys_to_review_and_shows_at_once() -> Result<(), Box<dyn Error>> {
    let setting = project("marks-undriven")?;
    marked(&setting)?;
    let hand = worker(&setting, Act::Concludes);
    assert_eq!(
        work(&setting, &order("a"), &hand)?,
        "a ended with exit code 0\na concluded t-0001\n"
    );
    assert_eq!(hand.role.borrow().as_str(), "work");
    assert_eq!(
        shown(&setting)?,
        [format!("f-0001 finding stated \"Tables parse\" · {CAUSE}")]
    );
    Ok(())
}

#[test]
fn a_mark_made_again_after_the_reviews_began_awaits_reviews_of_its_own() -> Result<(), Box<dyn Error>> {
    let setting = driven_and_marked("marks-again")?;
    for name in ["a", "b"] {
        work(&setting, &order(name), &worker(&setting, Act::Leaves))?;
    }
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
    let again = worker(&setting, Act::Clears);
    assert_eq!(
        work(&setting, &order("d"), &again)?,
        "d ended with exit code 0\nd cleared the mark of f-0001\n"
    );
    assert_eq!(again.role.borrow().as_str(), "review");
    Ok(())
}
