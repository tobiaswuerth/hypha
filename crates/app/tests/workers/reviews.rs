use std::error::Error;

use hypha_app::{Order, Setting, snapshot, work};
use hypha_domain::audit::Trouble;
use hypha_domain::drive::{ON, YES};
use hypha_domain::kinds::Kind;
use hypha_domain::policy::USUAL;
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

pub(super) fn settled(setting: &Setting) -> Result<(), Box<dyn Error>> {
    let done = Node {
        status: Status::Done,
        criterion: "tables parse".to_owned(),
        ..Node::new("t-0001", Kind::Task, "Parse tables")
    };
    seed(setting, done, "human")?;
    seed(setting, finding("f-0001", "Tables parse"), "c")?;
    let site = find(&setting.directory)?;
    write(&site, |ledger| {
        ledger.insert_link(&Link::new("f-0001", Relation::DerivedFrom, "t-0001"))
    })?;
    Ok(())
}

pub(super) fn lists(setting: &Setting) -> Result<(), Box<dyn Error>> {
    seed(setting, Node::new("t-0002", Kind::Task, "Parse lists"), "human")
}

#[test]
fn a_ready_task_is_worked_before_a_finding_of_a_settled_task_is_reviewed_and_the_review_comes_next()
-> Result<(), Box<dyn Error>> {
    let setting = project("job-work-first")?;
    settled(&setting)?;
    lists(&setting)?;
    let first = worker(&setting, Act::Looks);
    work(&setting, &order("a"), &first)?;
    assert_eq!(first.role.borrow().as_str(), "work");
    let said = first.said.borrow().concat();
    assert!(said.contains("\na works on t-0002 \"Parse lists\"\n"), "{said}");
    claim(&setting, "t-0002", "z", 0, NOW + 900)?;
    let second = worker(&setting, Act::Verifies);
    work(&setting, &order("b"), &second)?;
    assert_eq!(second.role.borrow().as_str(), "review");
    Ok(())
}

#[test]
fn a_finding_of_a_settled_task_is_reviewed_when_no_task_is_ready() -> Result<(), Box<dyn Error>> {
    let setting = project("job-reviews")?;
    settled(&setting)?;
    let hand = worker(&setting, Act::Verifies);
    assert_eq!(
        work(&setting, &order("a"), &hand)?,
        "a ended with exit code 0\na reviewed: 1 finding settled\n"
    );
    assert_eq!(hand.role.borrow().as_str(), "review");
    let said = hand.said.borrow().concat();
    assert!(said.contains("\na reviews t-0001 \"Parse tables\"\n"), "{said}");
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

fn parsed_lists(setting: &Setting) -> Result<(), Box<dyn Error>> {
    let done = Node {
        status: Status::Done,
        ..Node::new("t-0002", Kind::Task, "Parse lists")
    };
    seed(setting, done, "human")
}

fn reviewed(setting: &Setting) -> Result<String, Box<dyn Error>> {
    let hand = worker(setting, Act::Verifies);
    work(setting, &order("a"), &hand)?;
    let said = hand.said.borrow().concat();
    Ok(said)
}

#[test]
fn the_review_takes_the_task_of_the_newest_finding_first() -> Result<(), Box<dyn Error>> {
    let setting = project("job-review-newest")?;
    settled(&setting)?;
    parsed_lists(&setting)?;
    seed(&setting, finding("f-0002", "Lists parse"), "c")?;
    write(&find(&setting.directory)?, |ledger| {
        ledger.insert_link(&Link::new("f-0002", Relation::DerivedFrom, "t-0002"))
    })?;
    let said = reviewed(&setting)?;
    assert!(
        said.contains(
            "
a reviews t-0002 \"Parse lists\"
"
        ),
        "{said}"
    );
    Ok(())
}

#[test]
fn a_finding_of_two_settled_tasks_is_reviewed_with_the_first_it_derives_from() -> Result<(), Box<dyn Error>> {
    let setting = project("job-review-first-source")?;
    settled(&setting)?;
    parsed_lists(&setting)?;
    write(&find(&setting.directory)?, |ledger| {
        ledger.insert_link(&Link::new("f-0001", Relation::DerivedFrom, "t-0002"))
    })?;
    let said = reviewed(&setting)?;
    assert!(
        said.contains(
            "
a reviews t-0001 \"Parse tables\"
"
        ),
        "{said}"
    );
    Ok(())
}

pub(super) fn unverified(setting: &Setting) -> Result<Vec<(String, bool)>, Box<dyn Error>> {
    let concerns = snapshot(&setting.directory, NOW)?.concerns;
    Ok(concerns
        .into_iter()
        .filter(|concern| concern.trouble == Trouble::Unverified)
        .map(|concern| (concern.subject, concern.asking))
        .collect())
}

pub(super) fn asked(setting: &Setting) -> Result<Vec<String>, Box<dyn Error>> {
    Ok(unverified(setting)?
        .into_iter()
        .filter(|(_, asking)| *asking)
        .map(|(subject, _)| subject)
        .collect())
}

#[test]
fn a_review_that_settles_nothing_is_tried_once_more_and_then_the_finding_stays_unverified_without_asking_the_human()
-> Result<(), Box<dyn Error>> {
    let setting = project("job-unreviewed")?;
    settled(&setting)?;
    write(&find(&setting.directory)?, |ledger| ledger.set(ON, YES))?;
    for _ in 0..USUAL.reviews {
        assert_eq!(asked(&setting)?, Vec::<String>::new());
        let hand = worker(&setting, Act::Leaves);
        let ended = work(&setting, &order("a"), &hand)?;
        assert_eq!(ended, "a ended with exit code 1\na settled no finding\n");
        assert_eq!(hand.role.borrow().as_str(), "review");
    }
    assert_eq!(task(&setting, "f-0001")?.status, Status::Stated);
    lists(&setting)?;
    let next = worker(&setting, Act::Concludes);
    assert_eq!(
        work(&setting, &order("a"), &next)?,
        "a ended with exit code 0\na concluded t-0002\n"
    );
    assert_eq!(next.role.borrow().as_str(), "work");
    let unreviewed = ["a", "review", "a ended with exit code 1", "unreviewed"].map(str::to_owned);
    assert_eq!(kept(&setting, "t-0001")?, [unreviewed.clone(), unreviewed]);
    assert_eq!(asked(&setting)?, Vec::<String>::new());
    let listed = unverified(&setting)?;
    assert!(listed.iter().all(|(_, asking)| !asking), "{listed:?}");
    assert!(
        listed
            .iter()
            .any(|(subject, _)| subject == "f-0001 finding stated \"Tables parse\" · from t-0001"),
        "{listed:?}"
    );
    Ok(())
}

#[test]
fn a_finding_of_two_settled_tasks_gets_two_reviews_in_all() -> Result<(), Box<dyn Error>> {
    let setting = project("job-two-tasks")?;
    settled(&setting)?;
    let other = Node {
        status: Status::Done,
        ..Node::new("t-0003", Kind::Task, "Parse cells")
    };
    seed(&setting, other, "human")?;
    write(&find(&setting.directory)?, |ledger| {
        ledger.set(ON, YES)?;
        ledger.insert_link(&Link::new("f-0001", Relation::DerivedFrom, "t-0003"))
    })?;
    for _ in 0..USUAL.reviews {
        let hand = worker(&setting, Act::Leaves);
        work(&setting, &order("a"), &hand)?;
        assert_eq!(hand.role.borrow().as_str(), "review");
    }
    lists(&setting)?;
    let next = worker(&setting, Act::Concludes);
    work(&setting, &order("a"), &next)?;
    assert_eq!(next.role.borrow().as_str(), "work");
    Ok(())
}

#[test]
fn a_finding_written_after_the_reviews_began_awaits_a_review_of_its_own() -> Result<(), Box<dyn Error>> {
    let setting = project("job-late")?;
    settled(&setting)?;
    for name in ["a", "b"] {
        work(&setting, &order(name), &worker(&setting, Act::Leaves))?;
    }
    seed(&setting, finding("f-0002", "Lists parse"), "c")?;
    let site = find(&setting.directory)?;
    write(&site, |ledger| {
        ledger.insert_link(&Link::new("f-0002", Relation::DerivedFrom, "t-0001"))
    })?;
    let again = worker(&setting, Act::Verifies);
    assert_eq!(
        work(&setting, &order("d"), &again)?,
        "d ended with exit code 0\nd reviewed: 1 finding settled\n"
    );
    assert_eq!(again.role.borrow().as_str(), "review");
    let brief = again.brief.borrow().clone();
    assert!(brief.contains("f-0002 finding stated"), "{brief}");
    Ok(())
}

#[test]
fn a_named_task_or_a_claim_of_the_name_comes_before_a_review() -> Result<(), Box<dyn Error>> {
    let setting = project("job-first")?;
    settled(&setting)?;
    lists(&setting)?;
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
