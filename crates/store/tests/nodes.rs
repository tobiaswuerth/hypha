use std::error::Error;

use hypha_domain::answers::{Code, Failure};
use hypha_domain::kinds::{KINDS, Kind};
use hypha_domain::statuses::Status;
use hypha_domain::values::{Claim, Node};
use hypha_store::{Site, create, read, write};
use hypha_testkit::fresh;
use rusqlite::Connection;

fn site(name: &str) -> Result<Site, Box<dyn Error>> {
    Ok(create(&fresh!(name)?)?)
}

fn node(id: &str, kind: Kind, title: &str) -> Node {
    Node {
        author: "a".to_owned(),
        created_at: 100,
        created_seq: 1,
        updated_at: 100,
        ..Node::new(id, kind, title)
    }
}

fn claim(owner: &str) -> Claim {
    Claim {
        owner: owner.to_owned(),
        session: u64::MAX,
        lease_until: 900,
        taken_at: 50,
    }
}

#[test]
fn every_kind_in_every_status_reads_back_as_it_was_written() -> Result<(), Box<dyn Error>> {
    let site = site("kinds")?;
    let mut written = Vec::new();
    for kind in KINDS {
        for (index, &status) in kind.statuses().iter().enumerate() {
            let claim = (status == Status::Claimed).then(|| claim("b"));
            written.push(Node {
                status,
                claim,
                body: "a body\nover two lines".to_owned(),
                area: "ingest/pdf".to_owned(),
                tags: vec!["one".to_owned(), "two".to_owned()],
                refs: vec!["src/a.rs#L10-20".to_owned(), "test:parses".to_owned()],
                criterion: "it holds".to_owned(),
                recipient: "b".to_owned(),
                priority: 3,
                review: index % 2 == 0,
                fence: 4,
                version: 7,
                ..node(&format!("{}-{index}", kind.prefix()), kind, "a title")
            });
        }
    }
    write(&site, |ledger| {
        written.iter().try_for_each(|node| {
            assert!(ledger.insert_node(node)?);
            Ok(())
        })
    })?;
    assert_eq!(written.len(), 25);
    for node in &written {
        assert_eq!(read(&site, |ledger| ledger.node(&node.id))?.as_ref(), Some(node));
    }
    assert_eq!(read(&site, |ledger| ledger.node("g-none"))?, None);
    Ok(())
}

#[test]
fn a_taken_id_is_not_inserted_again() -> Result<(), Box<dyn Error>> {
    let site = site("taken")?;
    let first = node("t-0001", Kind::Task, "first");
    let inserted = write(&site, |ledger| {
        Ok([
            ledger.insert_node(&first)?,
            ledger.insert_node(&node("t-0001", Kind::Task, "second"))?,
            ledger.insert_node(&node("t-0002", Kind::Task, "second"))?,
        ])
    })?;
    assert_eq!(inserted, [true, false, true]);
    assert_eq!(read(&site, |ledger| ledger.node("t-0001"))?, Some(first));
    Ok(())
}

#[test]
fn set_fields_writes_the_fields_and_raises_the_version() -> Result<(), Box<dyn Error>> {
    let site = site("fields")?;
    let original = node("g-0001", Kind::Goal, "before");
    let changed = Node {
        title: "after".to_owned(),
        body: "a body".to_owned(),
        criterion: "when it works".to_owned(),
        area: "eval".to_owned(),
        tags: vec!["fast".to_owned()],
        refs: vec!["docs/a.md".to_owned()],
        recipient: "all".to_owned(),
        priority: 1,
        updated_at: 200,
        ..original.clone()
    };
    let done = write(&site, |ledger| {
        ledger.insert_node(&original)?;
        Ok([
            ledger.set_fields(&changed)?,
            ledger.set_fields(&node("g-none", Kind::Goal, "none"))?,
        ])
    })?;
    assert_eq!(done, [true, false]);
    let expected = Node { version: 2, ..changed };
    assert_eq!(read(&site, |ledger| ledger.node("g-0001"))?, Some(expected));
    Ok(())
}

#[test]
fn set_status_frees_a_claim_and_keeps_its_fence() -> Result<(), Box<dyn Error>> {
    let site = site("status")?;
    let claimed = Node {
        status: Status::Claimed,
        claim: Some(claim("b")),
        fence: 3,
        ..node("t-0001", Kind::Task, "a task")
    };
    let done = write(&site, |ledger| {
        ledger.insert_node(&claimed)?;
        Ok([
            ledger.set_status("t-0001", Status::Done, 300)?,
            ledger.set_status("t-none", Status::Done, 300)?,
        ])
    })?;
    assert_eq!(done, [true, false]);
    let expected = Node {
        status: Status::Done,
        claim: None,
        version: 2,
        updated_at: 300,
        ..claimed
    };
    assert_eq!(read(&site, |ledger| ledger.node("t-0001"))?, Some(expected));
    Ok(())
}

#[test]
fn set_review_changes_the_flag_only_when_it_differs() -> Result<(), Box<dyn Error>> {
    let site = site("review")?;
    let done = write(&site, |ledger| {
        ledger.insert_node(&node("f-0001", Kind::Finding, "a finding"))?;
        Ok([
            ledger.set_review("f-0001", false, 200)?,
            ledger.set_review("f-0001", true, 200)?,
            ledger.set_review("f-0001", true, 300)?,
        ])
    })?;
    assert_eq!(done, [false, true, false]);
    let found = read(&site, |ledger| ledger.node("f-0001"))?.ok_or("no finding")?;
    assert_eq!((found.review, found.version, found.updated_at), (true, 2, 200));
    let cleared = write(&site, |ledger| ledger.set_review("f-0001", false, 400))?;
    assert!(cleared);
    let found = read(&site, |ledger| ledger.node("f-0001"))?.ok_or("no finding")?;
    assert_eq!((found.review, found.version), (false, 3));
    Ok(())
}

#[test]
fn a_failed_write_leaves_nothing_behind() -> Result<(), Box<dyn Error>> {
    let site = site("rollback")?;
    let failed = write(&site, |ledger| -> Result<(), Failure> {
        ledger.insert_node(&node("t-0001", Kind::Task, "a task"))?;
        Err(Failure::new(Code::Refused, "refused after the insert"))
    });
    assert_eq!(failed.err().map(|failure| failure.code), Some(Code::Refused));
    assert_eq!(read(&site, |ledger| ledger.node("t-0001"))?, None);
    Ok(())
}

#[test]
fn a_read_cannot_write() -> Result<(), Box<dyn Error>> {
    let site = site("readonly")?;
    let failure = read(&site, |ledger| {
        ledger.insert_node(&node("t-0001", Kind::Task, "a task"))
    })
    .err()
    .ok_or("a read wrote")?;
    assert_eq!(failure.code, Code::Storage);
    assert!(failure.message.starts_with(&site.store.display().to_string()));
    assert!(
        failure
            .message
            .ends_with(": check that you may read and write the store and its folder"),
        "{}",
        failure.message
    );
    assert_eq!(read(&site, |ledger| ledger.node("t-0001"))?, None);
    Ok(())
}

#[test]
fn an_unknown_kind_in_a_row_is_refused_as_storage() -> Result<(), Box<dyn Error>> {
    let site = site("unknown")?;
    Connection::open(&site.store)?.execute(
        "INSERT INTO node (id, kind, title, status, author, created_at, created_seq, updated_at)
         VALUES ('x-0001', 'gizmo', 'a gizmo', 'open', 'a', 0, 0, 0)",
        [],
    )?;
    let failure = read(&site, |ledger| ledger.node("x-0001"))
        .err()
        .ok_or("an unknown kind was read")?;
    assert_eq!(failure.code, Code::Storage);
    assert!(failure.message.starts_with(&site.store.display().to_string()));
    assert!(
        failure
            .message
            .ends_with("the store holds the unknown kind gizmo: upgrade hypha")
    );
    Ok(())
}
