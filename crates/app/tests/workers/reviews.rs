use std::error::Error;

use hypha_app::{Order, Setting, work};
use hypha_domain::kinds::Kind;
use hypha_domain::relations::Relation;
use hypha_domain::statuses::Status;
use hypha_domain::values::{Link, Node};
use hypha_store::{find, write};

use super::{Act, order, worker};
use super::{free, kept, task};
use crate::common::{NOW, claim, project, seed};

fn finding(id: &str, title: &str) -> Node {
    Node {
        refs: vec!["src/tables.rs#L1".to_owned()],
        ..Node::new(id, Kind::Finding, title)
    }
}

fn settled(setting: &Setting) -> Result<(), Box<dyn Error>> {
    let done = Node {
        status: Status::Done,
        criterion: "tables parse".to_owned(),
        ..Node::new("t-0001", Kind::Task, "Parse tables")
    };
    seed(setting, done, "human")?;
    seed(setting, finding("f-0001", "Tables parse"), "c")?;
    seed(setting, Node::new("t-0002", Kind::Task, "Parse lists"), "human")?;
    let site = find(&setting.directory)?;
    write(&site, |ledger| {
        ledger.insert_link(&Link::new("f-0001", Relation::DerivedFrom, "t-0001"))
    })?;
    Ok(())
}

#[test]
fn a_finding_of_a_settled_task_is_reviewed_before_a_ready_task_is_worked() -> Result<(), Box<dyn Error>> {
    let setting = project("job-reviews")?;
    settled(&setting)?;
    let hand = worker(&setting, Act::Verifies);
    assert_eq!(
        work(&setting, &order("a"), &hand)?,
        "a ended with exit code 0\na reviewed: 1 finding settled\n"
    );
    assert_eq!(hand.role.borrow().as_str(), "review");
    let said = hand.said.borrow().concat();
    assert!(
        said.contains("\na reviews findings t-0001 \"Parse tables\"\n"),
        "{said}"
    );
    let brief = hand.brief.borrow().clone();
    assert!(
        brief.contains("\n\nWHAT TO REVIEW\nt-0001 \"Parse tables\" is settled, and the findings below"),
        "{brief}"
    );
    assert!(brief.contains("done when: tables parse\n"), "{brief}");
    assert!(
        brief.contains("f-0001 finding stated v1 p2 \"Tables parse\""),
        "{brief}"
    );
    assert_eq!(task(&setting, "f-0001")?.status, Status::Verified);
    assert_eq!(task(&setting, "t-0002")?.claim, None);
    assert_eq!(
        kept(&setting, "t-0001")?,
        [["a", "review", "a ended with exit code 0", "reviewed"].map(str::to_owned)]
    );
    free(&setting, &hand)
}

#[test]
fn a_retracted_finding_counts_as_settled_too() -> Result<(), Box<dyn Error>> {
    let setting = project("job-retracts")?;
    settled(&setting)?;
    let hand = worker(&setting, Act::Retracts);
    assert_eq!(
        work(&setting, &order("a"), &hand)?,
        "a ended with exit code 0\na reviewed: 1 finding settled\n"
    );
    assert_eq!(task(&setting, "f-0001")?.status, Status::Retracted);
    Ok(())
}

#[test]
fn a_review_that_settles_nothing_is_not_repeated_for_the_same_finding() -> Result<(), Box<dyn Error>> {
    let setting = project("job-unreviewed")?;
    settled(&setting)?;
    let first = work(&setting, &order("a"), &worker(&setting, Act::Leaves))?;
    assert_eq!(first, "a ended with exit code 1\na settled no finding\n");
    assert_eq!(task(&setting, "f-0001")?.status, Status::Stated);
    let second = worker(&setting, Act::Concludes);
    assert_eq!(
        work(&setting, &order("a"), &second)?,
        "a ended with exit code 0\na concluded t-0002\n"
    );
    assert_eq!(second.role.borrow().as_str(), "work");
    assert_eq!(
        kept(&setting, "t-0001")?,
        [["a", "review", "a ended with exit code 1", "unreviewed"].map(str::to_owned)]
    );
    Ok(())
}

#[test]
fn a_review_that_began_before_the_finding_was_written_does_not_count() -> Result<(), Box<dyn Error>> {
    let setting = project("job-early")?;
    settled(&setting)?;
    let early = worker(&setting, Act::Leaves);
    early.clock.set(NOW - 50);
    work(&setting, &order("a"), &early)?;
    let again = worker(&setting, Act::Verifies);
    assert_eq!(
        work(&setting, &order("b"), &again)?,
        "b ended with exit code 0\nb reviewed: 1 finding settled\n"
    );
    Ok(())
}

#[test]
fn a_named_task_or_a_claim_of_the_name_comes_before_a_review() -> Result<(), Box<dyn Error>> {
    let setting = project("job-first")?;
    settled(&setting)?;
    let wanted = Order {
        task: Some("t-0002".to_owned()),
        ..order("a")
    };
    assert_eq!(
        work(&setting, &wanted, &worker(&setting, Act::Leaves))?,
        "a ended with exit code 1\na left t-0002 without a result: it is handed back with a checkpoint\n"
    );
    claim(&setting, "t-0002", "b", 0, NOW + 900)?;
    let held = worker(&setting, Act::Concludes);
    assert_eq!(
        work(&setting, &order("b"), &held)?,
        "b ended with exit code 0\nb concluded t-0002\n"
    );
    assert_eq!(task(&setting, "f-0001")?.status, Status::Stated);
    Ok(())
}

#[test]
fn only_a_stated_finding_of_a_settled_task_is_up_for_review() -> Result<(), Box<dyn Error>> {
    let setting = project("job-unripe")?;
    seed(&setting, Node::new("t-0001", Kind::Task, "Parse tables"), "human")?;
    seed(&setting, finding("f-0001", "Tables parse"), "c")?;
    seed(
        &setting,
        Node::new("hy-0001", Kind::Hypothesis, "Inserts are slow"),
        "human",
    )?;
    seed(&setting, finding("f-0002", "Inserts are slow"), "c")?;
    let site = find(&setting.directory)?;
    write(&site, |ledger| {
        ledger.insert_link(&Link::new("f-0001", Relation::DerivedFrom, "t-0001"))?;
        ledger.insert_link(&Link::new("f-0002", Relation::DerivedFrom, "hy-0001"))
    })?;
    let hand = worker(&setting, Act::Concludes);
    assert_eq!(
        work(&setting, &order("a"), &hand)?,
        "a ended with exit code 0\na concluded t-0001\n"
    );
    assert_eq!(hand.role.borrow().as_str(), "work");
    Ok(())
}
