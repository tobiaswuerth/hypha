mod acts;
mod common;

use std::error::Error;

use acts::{act, added, stored};
use common::{NOW, claim, named, project, seed};
use hypha_app::{Arguments, CONCLUDE, NEXT, REVIEW, UPDATE};
use hypha_domain::audit::{BEHIND_NODES, IDLE_SECONDS};
use hypha_domain::drive::{ON, YES};
use hypha_domain::jobs::MOST_REVIEWS;
use hypha_domain::kinds::Kind;
use hypha_domain::relations::Relation;
use hypha_domain::statuses::Status;
use hypha_domain::values::{Job, Link, Node};
use hypha_store::{find, write};

const LATER: i64 = NOW + IDLE_SECONDS;

fn evidenced(id: &str, title: &str) -> Node {
    Node {
        refs: vec!["src/a.rs#L1".to_owned()],
        ..Node::new(id, Kind::Finding, title)
    }
}

#[test]
fn an_empty_project_has_nothing_to_review() -> Result<(), Box<dyn Error>> {
    let setting = project("reviewless")?;
    let answer = act(&REVIEW, &named(&setting, "a", NOW), Arguments::default())?;
    assert!(answer.starts_with("nothing to review: no marks, gaps, contradictions or stale claims\n"));
    Ok(())
}

fn troubles(own: &str) -> Vec<String> {
    vec![
        "MARKED     1 node marked for review\n           t-0001 task open \"Merge spans\" · f-0001 was retracted: \
         scans have no lines: hypha update t-0001 --reviewed\n"
            .to_owned(),
        "EVIDENCE   1 finding without evidence\n           f-0002 finding stated \"Fonts break the parser\": hypha \
         update f-0002 --refs <file#L10-20>\n"
            .to_owned(),
        "VERIFY     1 finding of a done task not verified\n           f-0003 finding stated \"Tables need lines\" · \
         from t-0002: hypha update f-0003 --status verified\n"
            .to_owned(),
        format!(
            "OWN TEST   1 finding verified by its author's test\n           {own} finding verified \"Headers are \
             bold\" · verified by own test bold_headers: hypha show {own}\n"
        ),
        "CONTRADICT  1 node both supported and opposed\n".to_owned(),
        "STALE      1 stale claim\n           b on t-0003, no checkpoint for 1 d: hypha next --task t-0003\n"
            .to_owned(),
        "SPLIT      1 claim held over 2 h\n           b on t-0003, claimed 1 d ago: hypha add task \"<part>\" --parent \
         t-0003 --criterion \"<how to tell>\"\n"
            .to_owned(),
        "SETTLED    1 open goal with all its tasks settled\n           g-0001 goal open \"Tables parse\" · 1 of 1 \
         tasks settled; check its criterion: hypha update g-0001 --status met\n"
            .to_owned(),
        "UNTESTED   1 hypothesis nothing tests\n".to_owned(),
        "SUMMARY    1 area behind its summary\n           eval: 10 nodes and no summary: hypha add task \"Summarise \
         eval\" --criterion \"a current summary covers eval\" --area eval --priority 3\n"
            .to_owned(),
        "IDLE       1 ready task nobody took for a day\n           t-0001 task open \"Merge spans\" · untouched for \
         1 d: hypha next --task t-0001\n"
            .to_owned(),
    ]
}

#[test]
fn a_driven_project_asks_the_human_to_verify_a_finding_once_the_reviews_of_each_of_its_tasks_left_it_open()
-> Result<(), Box<dyn Error>> {
    let setting = project("reviewed-out")?;
    for id in ["t-0001", "t-0002"] {
        let done = Node {
            status: Status::Done,
            ..Node::new(id, Kind::Task, "Parse tables")
        };
        seed(&setting, done, "human")?;
    }
    seed(&setting, evidenced("f-0001", "Tables need lines"), "c")?;
    let site = find(&setting.directory)?;
    let reviewed = |task: &str| {
        write(&site, |ledger| {
            for _ in 0..MOST_REVIEWS {
                let n = ledger.start_job(&Job::new("r", "review", task, NOW))?;
                let ended = Job {
                    n,
                    ended_at: NOW,
                    result: "unreviewed".to_owned(),
                    ..Job::new("r", "review", task, NOW)
                };
                ledger.end_job(&ended)?;
            }
            Ok(())
        })
    };
    write(&site, |ledger| {
        ledger.set(ON, YES)?;
        ledger.insert_link(&Link::new("f-0001", Relation::DerivedFrom, "t-0001"))?;
        ledger.insert_link(&Link::new("f-0001", Relation::DerivedFrom, "t-0002"))
    })?;
    let human = named(&setting, "human", NOW);
    let asks = || act(&REVIEW, &human, Arguments::default()).map(|answer| answer.contains("VERIFY"));
    reviewed("t-0001")?;
    assert!(!asks()?, "t-0002 has had no review yet");
    reviewed("t-0002")?;
    assert!(asks()?);
    Ok(())
}

#[test]
fn review_lists_every_kind_of_trouble_with_a_command_to_settle_it() -> Result<(), Box<dyn Error>> {
    let setting = project("reviewing")?;
    let nodes = [
        evidenced("f-0001", "Spans need ruling lines"),
        Node::new("t-0001", Kind::Task, "Merge spans"),
        Node::new("f-0002", Kind::Finding, "Fonts break the parser"),
        Node {
            status: Status::Done,
            ..Node::new("t-0002", Kind::Task, "Parse tables")
        },
        evidenced("f-0003", "Tables need lines"),
        Node::new("hy-0001", Kind::Hypothesis, "Lines mark spans"),
        evidenced("f-0004", "Lines found in 9 of 10"),
        evidenced("f-0005", "Lines missing in scans"),
        Node::new("t-0003", Kind::Task, "Load the warehouse"),
        Node::new("g-0001", Kind::Goal, "Tables parse"),
    ];
    for node in nodes {
        seed(&setting, node, "human")?;
    }
    for place in 0..BEHIND_NODES {
        let done = Node {
            status: Status::Done,
            area: "eval".to_owned(),
            ..Node::new(&format!("t-e{place:03}"), Kind::Task, "Score a sample")
        };
        seed(&setting, done, "human")?;
    }
    let site = find(&setting.directory)?;
    write(&site, |ledger| {
        ledger.insert_link(&Link::new("t-0001", Relation::DerivedFrom, "f-0001"))?;
        ledger.insert_link(&Link::new("f-0003", Relation::DerivedFrom, "t-0002"))?;
        ledger.insert_link(&Link::new("f-0004", Relation::Supports, "hy-0001"))?;
        ledger.insert_link(&Link::new("f-0005", Relation::Opposes, "hy-0001"))?;
        ledger.insert_link(&Link::new("t-0002", Relation::PartOf, "g-0001"))
    })?;
    claim(&setting, "t-0003", "b", 0, LATER + IDLE_SECONDS)?;
    let call = named(&setting, "a", NOW);
    let retract = Arguments::default()
        .with("id", "f-0001")
        .with("status", "retracted")
        .with("reason", "scans have no lines");
    act(&UPDATE, &call, retract)?;
    let own = added(
        &call,
        "finding",
        "Headers are bold",
        Arguments::default().with("refs", vec!["a.rs".to_owned()]),
    )?;
    let verify = Arguments::default()
        .with("id", own.as_str())
        .with("status", "verified")
        .with("test", "bold_headers");
    act(&UPDATE, &call, verify)?;
    let answer = act(&REVIEW, &named(&setting, "a", LATER), Arguments::default())?;
    let expected = troubles(&own);
    for part in &expected {
        assert!(answer.contains(part.as_str()), "{part} in {answer}");
    }
    assert!(
        answer.starts_with("review: 11 things to look at, most urgent first\n"),
        "{answer}"
    );
    let summarising = Arguments::default()
        .with("area", "eval")
        .with("priority", 3_i64)
        .with("criterion", "the eval summary is current");
    added(&named(&setting, "a", LATER), "task", "Summarise eval", summarising)?;
    let hidden = act(&REVIEW, &named(&setting, "a", LATER), Arguments::default())?;
    assert!(!hidden.contains("SUMMARY"), "{hidden}");
    assert!(stored(&setting, "t-0001")?.review);
    Ok(())
}

#[test]
fn review_tells_the_author_of_a_finding_that_another_agent_verifies_it() -> Result<(), Box<dyn Error>> {
    let setting = project("authored")?;
    seed(&setting, Node::new("t-0001", Kind::Task, "Total the rows"), "human")?;
    let call = named(&setting, "a", NOW);
    act(&NEXT, &call, Arguments::default().with("task", "t-0001"))?;
    let given = Arguments::default()
        .with("finding", vec!["Totals are right".to_owned()])
        .with("refs", vec!["src/x.rs#L1".to_owned()]);
    act(&CONCLUDE, &call, given)?;
    let own = act(&REVIEW, &call, Arguments::default())?;
    assert!(
        own.contains(" · from t-0001: another agent verifies it, or hypha update f-"),
        "{own}"
    );
    assert!(own.contains(" --status verified --test <name>\n"), "{own}");
    let other = act(&REVIEW, &named(&setting, "b", NOW), Arguments::default())?;
    assert!(other.contains(" · from t-0001: hypha update f-"), "{other}");
    assert!(!other.contains("--test"), "{other}");
    Ok(())
}
