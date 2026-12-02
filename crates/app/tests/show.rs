mod acts;
mod common;

use std::error::Error;

use acts::{act, added, stored};
use common::{NOW, claim, named, project, seed};
use hypha_app::{Arguments, SHOW, Setting, UPDATE};
use hypha_domain::answers::Code;
use hypha_domain::kinds::Kind;
use hypha_domain::relations::Relation;
use hypha_domain::render::show::{MOST_BRANCH, MOST_DEPTH};
use hypha_domain::values::{Checkpoint, Link, Node};
use hypha_store::{find, write};

fn of(id: &str) -> Arguments {
    Arguments::default().with("id", id)
}

fn derive(setting: &Setting, pairs: &[(String, String)]) -> Result<(), Box<dyn Error>> {
    let site = find(&setting.directory)?;
    write(&site, |ledger| {
        for (source, target) in pairs {
            ledger.insert_link(&Link::new(source, Relation::DerivedFrom, target))?;
        }
        Ok(())
    })?;
    Ok(())
}

fn finding(id: &str) -> Node {
    Node {
        refs: vec![format!("src/{id}.rs")],
        ..Node::new(id, Kind::Finding, "A finding")
    }
}

#[test]
fn show_answers_with_the_node_its_claim_links_checkpoint_and_the_news() -> Result<(), Box<dyn Error>> {
    let setting = project("showing")?;
    let task = Node {
        area: "ingest".to_owned(),
        criterion: "every fixture parses".to_owned(),
        ..Node::new("t-0001", Kind::Task, "Parse tables")
    };
    seed(&setting, task, "human")?;
    claim(&setting, "t-0001", "b", 0, NOW + 600)?;
    let checkpoint = Checkpoint {
        task: "t-0001".to_owned(),
        seq: 3,
        at: NOW,
        agent: "b".to_owned(),
        done: "parsed the header".to_owned(),
        remaining: "the rows".to_owned(),
        decisions: String::new(),
        uncertain: String::new(),
        late: false,
    };
    let site = find(&setting.directory)?;
    write(&site, |ledger| ledger.insert_checkpoint(&checkpoint))?;
    let call = named(&setting, "a", NOW + 120);
    let more = Arguments::default()
        .with("from", vec!["t-0001".to_owned()])
        .with("refs", vec!["src/a.rs#L1".to_owned()]);
    let spans = added(&call, "finding", "Spans need ruling lines", more)?;
    let answer = act(&SHOW, &call, of("t-0001"))?;
    let expected = format!(
        "t-0001 task claimed v2 p2 \"Parse tables\"\n\
         area       ingest\n\
         by         human · 2 min ago\n\
         claimed    by b · 8 min left · fence 1\n\
         done when  every fixture parses\n\
         links in   derived_from {spans} finding stated \"Spans need ruling lines\"\n\
         checkpoint  2 min ago by b\n\
         \x20           done       parsed the header\n\
         \x20           remaining  the rows\n\
         SINCE YOUR LAST CALL  nothing new\n"
    );
    assert_eq!(answer, expected);
    assert_eq!(stored(&setting, "t-0001")?.version, 2);
    Ok(())
}

#[test]
fn show_gives_the_reason_of_a_status_change_to_another_agent() -> Result<(), Box<dyn Error>> {
    let setting = project("reasoned")?;
    seed(
        &setting,
        Node::new("hy-0001", Kind::Hypothesis, "Round trips keep the data"),
        "a",
    )?;
    let reason = "the round-trip test passed";
    let supported = of("hy-0001").with("status", "supported").with("reason", reason);
    act(&UPDATE, &named(&setting, "b", NOW), supported)?;
    let answer = act(&SHOW, &named(&setting, "c", NOW + 60), of("hy-0001"))?;
    assert!(
        answer.contains(&format!("\nsupported  by b 1 min ago: {reason}\n")),
        "{answer}"
    );
    Ok(())
}

#[test]
fn a_missing_node_is_refused_with_how_to_find_it() -> Result<(), Box<dyn Error>> {
    let setting = project("unknown")?;
    let refused = act(&SHOW, &named(&setting, "a", NOW), of("t-zzzz")).err();
    assert_eq!(
        refused.map(|failure| (failure.code, failure.message.lines().next().map(str::to_owned))),
        Some((
            Code::Missing,
            Some("no node t-zzzz: find its id with hypha find".to_owned())
        ))
    );
    Ok(())
}

#[test]
fn provenance_follows_derived_from_to_its_depth_and_says_what_lies_deeper() -> Result<(), Box<dyn Error>> {
    let setting = project("deep")?;
    let ids: Vec<String> = (0..=MOST_DEPTH + 1).map(|place| format!("f-{place:04}")).collect();
    for id in &ids {
        seed(&setting, finding(id), "b")?;
    }
    let pairs: Vec<(String, String)> = ids
        .iter()
        .zip(ids.iter().skip(1))
        .map(|(source, target)| (source.clone(), target.clone()))
        .collect();
    derive(&setting, &pairs)?;
    let answer = act(&SHOW, &named(&setting, "a", NOW), of("f-0000").with("provenance", true))?;
    let (_, traced) = answer.split_once("sources    ").ok_or("no provenance")?;
    let rows: Vec<&str> = traced.lines().map(str::trim).collect();
    assert_eq!(
        rows.first(),
        Some(&"f-0001 finding stated \"A finding\" · refs src/f-0001.rs")
    );
    assert_eq!(
        rows.get(MOST_DEPTH - 1),
        Some(&"f-0006 finding stated \"A finding\" · refs src/f-0006.rs")
    );
    assert_eq!(rows.get(MOST_DEPTH), Some(&"deeper: hypha show f-0006 --provenance"));
    Ok(())
}

#[test]
fn provenance_cuts_each_level_at_its_branch_budget_and_stops_at_a_cycle() -> Result<(), Box<dyn Error>> {
    let setting = project("branching")?;
    let sources: Vec<String> = (1..=MOST_BRANCH + 2).map(|place| format!("f-{place:04}")).collect();
    seed(&setting, finding("f-0000"), "b")?;
    for id in &sources {
        seed(&setting, finding(id), "b")?;
    }
    let mut pairs: Vec<(String, String)> = sources
        .iter()
        .map(|source| ("f-0000".to_owned(), source.clone()))
        .collect();
    pairs.push(("f-0001".to_owned(), "f-0000".to_owned()));
    derive(&setting, &pairs)?;
    let answer = act(&SHOW, &named(&setting, "a", NOW), of("f-0000").with("provenance", true))?;
    let (_, traced) = answer.split_once("sources    ").ok_or("no provenance")?;
    let rows: Vec<&str> = traced.lines().map(str::trim).collect();
    assert_eq!(
        rows.get(..3),
        Some(
            [
                "f-0001 finding stated \"A finding\" · refs src/f-0001.rs",
                "f-0000 finding stated \"A finding\" · refs src/f-0000.rs (see above)",
                "f-0002 finding stated \"A finding\" · refs src/f-0002.rs",
            ]
            .as_slice()
        )
    );
    assert_eq!(
        rows.get(5),
        Some(&"2 more: hypha find --linked f-0000 --relation derived_from")
    );
    Ok(())
}
