use std::error::Error;

use hypha_domain::kinds::Kind;
use hypha_domain::relations::Relation;
use hypha_domain::values::{Link, Node};
use hypha_store::{Site, create, read, write};
use hypha_testkit::fresh;

fn site(name: &str, nodes: &[(&str, Kind)], links: &[(&str, Relation, &str)]) -> Result<Site, Box<dyn Error>> {
    let site = create(&fresh!(name)?)?;
    write(&site, |ledger| {
        for (id, kind) in nodes {
            ledger.insert_node(&Node::new(id, *kind, "a title"))?;
        }
        for (seq, (source, relation, target)) in (1..).zip(links) {
            let link = Link {
                seq,
                author: "a".to_owned(),
                ..Link::new(source, *relation, target)
            };
            ledger.insert_link(&link)?;
        }
        Ok(())
    })?;
    Ok(site)
}

#[test]
fn a_link_is_unique_and_deleted_once() -> Result<(), Box<dyn Error>> {
    let site = site("unique", &[("t-0001", Kind::Task), ("g-0001", Kind::Goal)], &[])?;
    let link = Link {
        label: "on".to_owned(),
        ..Link::new("t-0001", Relation::Relates, "g-0001")
    };
    let other = Link::new("t-0001", Relation::PartOf, "g-0001");
    let done = write(&site, |ledger| {
        Ok([
            ledger.insert_link(&link)?,
            ledger.insert_link(&link)?,
            ledger.insert_link(&other)?,
            ledger.delete_link(&other)?,
            ledger.delete_link(&other)?,
        ])
    })?;
    assert_eq!(done, [true, false, true, true, false]);
    let goal = Node::new("g-0001", Kind::Goal, "a title");
    assert_eq!(read(&site, |ledger| ledger.links("t-0001"))?, [(link, goal)]);
    Ok(())
}

#[test]
fn links_of_a_node_go_both_ways_with_the_node_at_the_other_end() -> Result<(), Box<dyn Error>> {
    let nodes = [
        ("t-0001", Kind::Task),
        ("g-0001", Kind::Goal),
        ("f-0001", Kind::Finding),
    ];
    let site = site(
        "both",
        &nodes,
        &[
            ("t-0001", Relation::PartOf, "g-0001"),
            ("f-0001", Relation::DerivedFrom, "t-0001"),
        ],
    )?;
    let linked = read(&site, |ledger| ledger.links("t-0001"))?;
    let seen: Vec<(&str, &str, &str, i64)> = linked
        .iter()
        .map(|(link, node)| (link.source.as_str(), link.relation.name(), node.id.as_str(), link.seq))
        .collect();
    assert_eq!(
        seen,
        [
            ("t-0001", "part_of", "g-0001", 1),
            ("f-0001", "derived_from", "f-0001", 2)
        ]
    );
    assert!(linked.iter().all(|(link, _)| link.author == "a"));
    assert_eq!(read(&site, |ledger| ledger.links("g-0001"))?.len(), 1);
    Ok(())
}

#[test]
fn links_by_relation_and_blockers_of_a_task() -> Result<(), Box<dyn Error>> {
    let nodes = [
        ("t-0001", Kind::Task),
        ("t-0002", Kind::Task),
        ("q-0001", Kind::Question),
        ("g-0001", Kind::Goal),
    ];
    let site = site(
        "blockers",
        &nodes,
        &[
            ("q-0001", Relation::Blocks, "t-0001"),
            ("t-0001", Relation::PartOf, "g-0001"),
            ("t-0002", Relation::Blocks, "t-0001"),
        ],
    )?;
    let blocks = read(&site, |ledger| ledger.links_by(Relation::Blocks))?;
    let pairs: Vec<(&str, &str)> = blocks
        .iter()
        .map(|link| (link.source.as_str(), link.target.as_str()))
        .collect();
    assert_eq!(pairs, [("q-0001", "t-0001"), ("t-0002", "t-0001")]);
    let blockers = read(&site, |ledger| ledger.blockers("t-0001"))?;
    let ids: Vec<&str> = blockers.iter().map(|node| node.id.as_str()).collect();
    assert_eq!(ids, ["q-0001", "t-0002"]);
    assert_eq!(read(&site, |ledger| ledger.blockers("t-0002"))?, Vec::<Node>::new());
    let blocking = read(&site, |ledger| ledger.blocks())?;
    let seen: Vec<(&str, &str, &str)> = blocking
        .iter()
        .map(|(link, blocker)| (link.source.as_str(), link.target.as_str(), blocker.id.as_str()))
        .collect();
    assert_eq!(seen, [("q-0001", "t-0001", "q-0001"), ("t-0002", "t-0001", "t-0002")]);
    Ok(())
}

#[test]
fn marking_for_review_follows_derivations_and_spares_the_successor() -> Result<(), Box<dyn Error>> {
    let nodes = [
        ("f-000x", Kind::Finding),
        ("f-000s", Kind::Finding),
        ("f-000y", Kind::Finding),
        ("f-000a", Kind::Finding),
        ("f-000b", Kind::Finding),
        ("f-000c", Kind::Finding),
        ("f-000d", Kind::Finding),
        ("q-0001", Kind::Question),
        ("hy-0001", Kind::Hypothesis),
        ("hy-0002", Kind::Hypothesis),
        ("t-0001", Kind::Task),
    ];
    let links = [
        ("f-000a", Relation::DerivedFrom, "f-000x"),
        ("f-000b", Relation::DerivedFrom, "f-000a"),
        ("f-000c", Relation::DerivedFrom, "f-000b"),
        ("f-000x", Relation::DerivedFrom, "f-000c"),
        ("f-000s", Relation::DerivedFrom, "f-000x"),
        ("f-000y", Relation::DerivedFrom, "f-000s"),
        ("f-000d", Relation::Relates, "f-000x"),
        ("f-000x", Relation::Answers, "q-0001"),
        ("f-000x", Relation::Supports, "hy-0001"),
        ("f-000x", Relation::Opposes, "hy-0002"),
        ("f-000x", Relation::Relates, "t-0001"),
    ];
    let site = site("mark", &nodes, &links)?;
    let marked = write(&site, |ledger| ledger.mark_review("f-000x", Some("f-000s"), 500))?;
    assert_eq!(marked, ["f-000a", "f-000b", "f-000c", "hy-0001", "hy-0002", "q-0001"]);
    for (id, _) in nodes {
        let node = read(&site, |ledger| ledger.node(id))?.ok_or("a node went missing")?;
        let expected = marked.iter().any(|marked| marked == id);
        assert_eq!((node.review, node.version == 2), (expected, expected), "{id}");
    }
    let again = write(&site, |ledger| ledger.mark_review("f-000x", None, 600))?;
    assert_eq!(again.len(), 8);
    assert!(again.iter().any(|id| id == "f-000y"));
    let first = read(&site, |ledger| ledger.node("f-000a"))?.ok_or("no finding")?;
    assert_eq!((first.version, first.updated_at), (3, 600));
    Ok(())
}
