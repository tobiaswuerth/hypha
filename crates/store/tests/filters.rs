use std::error::Error;

use hypha_domain::kinds::Kind;
use hypha_domain::relations::Relation;
use hypha_domain::statuses::Status;
use hypha_domain::values::{Change, Claim, Link, Node, Operation};
use hypha_store::{Filter, Site, create, read, write};
use hypha_testkit::fresh;

fn node(id: &str, kind: Kind, author: &str, area: &str, seq: i64) -> Node {
    Node {
        author: author.to_owned(),
        area: area.to_owned(),
        created_seq: seq,
        ..Node::new(id, kind, "a title")
    }
}

fn change(entity: &str, operation: Operation) -> Change {
    Change {
        seq: 0,
        at: 100,
        actor: "a".to_owned(),
        entity: entity.to_owned(),
        operation,
        detail: String::new(),
    }
}

fn graph(name: &str) -> Result<Site, Box<dyn Error>> {
    let site = create(&fresh!(name)?)?;
    let claimed = Node {
        status: Status::Claimed,
        claim: Some(Claim {
            owner: "b".to_owned(),
            session: 0,
            lease_until: 900,
            taken_at: 0,
        }),
        ..node("t-0001", Kind::Task, "a", "ingest/pdf", 2)
    };
    let question = Node {
        recipient: "human".to_owned(),
        ..node("q-0001", Kind::Question, "b", "", 4)
    };
    let nodes = [
        node("g-0001", Kind::Goal, "a", "ingest", 1),
        claimed,
        node("t-0002", Kind::Task, "c", "ingester", 3),
        question,
        node("f-0001", Kind::Finding, "b", "eval", 5),
    ];
    write(&site, |ledger| {
        for node in &nodes {
            ledger.insert_node(node)?;
            ledger.append(&change(&node.id, Operation::Add))?;
        }
        ledger.insert_link(&Link::new("t-0001", Relation::PartOf, "g-0001"))?;
        ledger.insert_link(&Link::new("f-0001", Relation::DerivedFrom, "t-0001"))?;
        ledger.append(&change("t-0002", Operation::Edit))?;
        Ok(())
    })?;
    Ok(site)
}

fn ids(site: &Site, filter: &Filter) -> Result<Vec<String>, Box<dyn Error>> {
    let nodes = read(site, |ledger| ledger.nodes(filter))?;
    Ok(nodes.into_iter().map(|node| node.id).collect())
}

#[test]
fn each_filter_narrows_the_nodes_and_newer_ones_come_first() -> Result<(), Box<dyn Error>> {
    let site = graph("filters")?;
    let cases: [(Filter, &[&str]); 13] = [
        (Filter::default(), &["f-0001", "q-0001", "t-0002", "t-0001", "g-0001"]),
        (
            Filter {
                kind: Some(Kind::Task),
                ..Filter::default()
            },
            &["t-0002", "t-0001"],
        ),
        (
            Filter {
                status: Some(Status::Open),
                ..Filter::default()
            },
            &["q-0001", "t-0002", "g-0001"],
        ),
        (
            Filter {
                area: Some("ingest".to_owned()),
                ..Filter::default()
            },
            &["t-0001", "g-0001"],
        ),
        (
            Filter {
                area: Some("ingest/pdf".to_owned()),
                ..Filter::default()
            },
            &["t-0001"],
        ),
        (
            Filter {
                owner: Some("b".to_owned()),
                ..Filter::default()
            },
            &["t-0001"],
        ),
        (
            Filter {
                author: Some("b".to_owned()),
                ..Filter::default()
            },
            &["f-0001", "q-0001"],
        ),
        (
            Filter {
                recipient: Some("human".to_owned()),
                ..Filter::default()
            },
            &["q-0001"],
        ),
        (
            Filter {
                linked: Some("t-0001".to_owned()),
                ..Filter::default()
            },
            &["f-0001", "g-0001"],
        ),
        (
            Filter {
                linked: Some("t-0001".to_owned()),
                relation: Some(Relation::PartOf),
                ..Filter::default()
            },
            &["g-0001"],
        ),
        (
            Filter {
                relation: Some(Relation::DerivedFrom),
                ..Filter::default()
            },
            &["f-0001", "t-0001"],
        ),
        (
            Filter {
                since: Some(5),
                ..Filter::default()
            },
            &["t-0002"],
        ),
        (
            Filter {
                kind: Some(Kind::Task),
                area: Some("ingest".to_owned()),
                ..Filter::default()
            },
            &["t-0001"],
        ),
    ];
    for (filter, expected) in cases {
        assert_eq!(ids(&site, &filter)?, expected, "{filter:?}");
    }
    Ok(())
}

#[test]
fn every_area_in_use_is_listed_once() -> Result<(), Box<dyn Error>> {
    let site = graph("areas")?;
    assert_eq!(
        read(&site, |ledger| ledger.areas())?,
        ["eval", "ingest", "ingest/pdf", "ingester"]
    );
    Ok(())
}
