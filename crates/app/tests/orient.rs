mod common;

use std::error::Error;

use common::{NOW, claim, named, project, seed};
use hypha_app::{ADD, Arguments, Call, NEXT, ORIENT, Setting, perform};
use hypha_domain::ago::MINUTE;
use hypha_domain::fields::MOST_TITLE_CHARS;
use hypha_domain::kinds::Kind;
use hypha_domain::relations::Relation;
use hypha_domain::statuses::Status;
use hypha_domain::values::{Checkpoint, EVERYONE, Link, Node};
use hypha_store::{find, write};

fn node(id: &str, kind: Kind, area: &str, title: &str) -> Node {
    Node {
        area: area.to_owned(),
        ..Node::new(id, kind, title)
    }
}

fn addressed(id: &str, kind: Kind, to: &str, title: &str) -> Node {
    Node {
        recipient: to.to_owned(),
        ..Node::new(id, kind, title)
    }
}

fn checkpoint(task: &str, agent: &str, done: &str) -> Checkpoint {
    Checkpoint {
        task: task.to_owned(),
        seq: 1,
        at: NOW,
        agent: agent.to_owned(),
        done: done.to_owned(),
        remaining: String::new(),
        decisions: String::new(),
        uncertain: String::new(),
        late: false,
    }
}

fn graph(setting: &Setting) -> Result<(), Box<dyn Error>> {
    let goal = Node {
        criterion: "all tables load".to_owned(),
        ..Node::new("g-0001", Kind::Goal, "Tables reach the warehouse")
    };
    let nodes = [
        goal,
        node("t-0001", Kind::Task, "", "Read the sheets"),
        node("t-0002", Kind::Task, "", "Find the sheets"),
        node("t-0003", Kind::Task, "ingest", "Parse tables"),
        node("t-0004", Kind::Task, "ingest", "Parse cells"),
        node("s-0001", Kind::Summary, "ingest", "Where ingest stands"),
        node("t-0005", Kind::Task, "ingest", "Merge cells"),
        node("t-0006", Kind::Task, "", "Load the warehouse"),
        node("f-0001", Kind::Finding, "ingest", "Spans need ruling lines"),
        addressed("q-0001", Kind::Question, "a", "Which parser?"),
        addressed("h-0001", Kind::Hint, "a", "Look at the parser first"),
        addressed("h-0002", Kind::Hint, EVERYONE, "Keep answers short"),
    ];
    for each in nodes {
        seed(setting, each, "human")?;
    }
    claim(setting, "t-0003", "a", 0, NOW + 60 * MINUTE)?;
    claim(setting, "t-0004", "b", 9, NOW + 60 * MINUTE)?;
    let links = [
        Link::new("t-0001", Relation::PartOf, "g-0001"),
        Link::new("t-0002", Relation::PartOf, "g-0001"),
        Link::new("f-0001", Relation::PartOf, "g-0001"),
        Link::new("f-0001", Relation::DerivedFrom, "t-0003"),
        Link::new("t-0005", Relation::Blocks, "t-0006"),
    ];
    let site = find(&setting.directory)?;
    write(&site, |ledger| {
        for link in &links {
            ledger.insert_link(link)?;
        }
        ledger.set_status("t-0002", Status::Done, NOW)?;
        ledger.set_review("f-0001", true, NOW)?;
        ledger.insert_checkpoint(&checkpoint("t-0003", "a", "parsed the header"))?;
        ledger.insert_checkpoint(&checkpoint("t-0004", "b", "split the cells"))
    })?;
    Ok(())
}

#[test]
fn orient_shows_the_agent_its_work_the_goals_the_others_and_what_is_ready() -> Result<(), Box<dyn Error>> {
    let setting = project("oriented")?;
    graph(&setting)?;
    let text = perform(&ORIENT, &named(&setting, "a", NOW + MINUTE))?;
    let expected = [
        format!("PROJECT    {}\n", setting.directory.display()),
        "YOU        agent a\n           holding t-0003 \"Parse tables\" · claimed 1 min ago · 1 h left · fence 1\n"
            .to_owned(),
        "           last checkpoint 1 min ago · done: parsed the header\n".to_owned(),
        "           recorded during t-0003: 1 finding (hypha show t-0003)\n".to_owned(),
        "           asked of you: q-0001 \"Which parser?\"\n".to_owned(),
        "HINTS      h-0002 from human: \"Keep answers short\"\n".to_owned(),
        "GOAL       g-0001 open \"Tables reach the warehouse\" · when: all tables load · 1 of 2 tasks settled\n"
            .to_owned(),
        "SINCE YOUR LAST CALL  first call of a: what others change from now on shows here\n".to_owned(),
        "                      ! h-0001 hint from human: \"Look at the parser first\"\n".to_owned(),
        "OTHERS     b on t-0004 ingest · checkpoint 1 min ago\n".to_owned(),
        "READY      t-0005 p2 · unblocks 1 · b in area \"Merge cells\" | t-0001 p2 \"Read the sheets\"\n".to_owned(),
        "ATTENTION  1 node marked for review · 1 finding without evidence: hypha review lists them\n".to_owned(),
        "MAP        ingest 5 s-0001 (2 behind)\n".to_owned(),
        "STORE      ".to_owned(),
    ];
    for part in &expected {
        assert!(text.contains(part.as_str()), "{part} in {text}");
    }
    Ok(())
}

#[test]
fn an_unnamed_caller_acts_as_the_human_or_under_its_nickname() -> Result<(), Box<dyn Error>> {
    let setting = project("nicknamed")?;
    let human = perform(&ORIENT, &Call::new(setting.clone(), NOW, 3, Arguments::default()))?;
    assert!(human.contains("YOU        human, HYPHA_AGENT not set: an agent sets HYPHA_AGENT=<its name>; you set"));
    assert!(!human.contains("SINCE YOUR LAST CALL"));
    let served = Call::new(setting, NOW, 3, Arguments::default()).in_session(9, "amber-fox-7k2q");
    let nicknamed = perform(&ORIENT, &served)?;
    assert!(nicknamed.contains("YOU        unnamed, acting as amber-fox-7k2q: set HYPHA_AGENT=<name>"));
    assert!(nicknamed.contains("SINCE YOUR LAST CALL  first call of amber-fox-7k2q"));
    Ok(())
}

#[test]
fn a_long_or_many_lined_criterion_or_note_keeps_its_first_line_up_to_a_title() -> Result<(), Box<dyn Error>> {
    let setting = project("briefed")?;
    let long = "x".repeat(MOST_TITLE_CHARS + 30);
    let kept = "x".repeat(MOST_TITLE_CHARS);
    let criteria = [
        ("g-0001", "Line one\nSECOND LINE would look like a section"),
        ("g-0002", long.as_str()),
    ];
    for (id, criterion) in criteria {
        let goal = Node {
            criterion: criterion.to_owned(),
            ..Node::new(id, Kind::Goal, "A goal")
        };
        seed(&setting, goal, "human")?;
    }
    seed(&setting, Node::new("t-0001", Kind::Task, "Parse tables"), "human")?;
    claim(&setting, "t-0001", "a", 0, NOW + 60 * MINUTE)?;
    let site = find(&setting.directory)?;
    write(&site, |ledger| {
        ledger.insert_checkpoint(&checkpoint("t-0001", "a", &long))
    })?;
    let text = perform(&ORIENT, &named(&setting, "a", NOW))?;
    for part in [
        "g-0001 open \"A goal\" · when: Line one… (hypha show g-0001) · no tasks yet".to_owned(),
        format!("g-0002 open \"A goal\" · when: {kept}… (hypha show g-0002) · no tasks yet"),
        format!("last checkpoint just now · done: {kept}… (hypha show t-0001)\n"),
    ] {
        assert!(text.contains(&part), "{part} in {text}");
    }
    assert!(!text.contains("SECOND LINE"), "{text}");
    Ok(())
}

#[test]
fn late_checkpoints_are_left_out_and_only_what_was_recorded_since_the_claim_counts() -> Result<(), Box<dyn Error>> {
    let setting = project("recorded")?;
    seed(&setting, node("t-0001", Kind::Task, "", "Parse tables"), "human")?;
    seed(&setting, node("t-0002", Kind::Task, "", "Merge cells"), "human")?;
    seed(&setting, node("f-0001", Kind::Finding, "", "Spans need lines"), "human")?;
    let site = find(&setting.directory)?;
    write(&site, |ledger| {
        ledger.insert_link(&Link::new("f-0001", Relation::DerivedFrom, "t-0001"))
    })?;
    for (agent, task) in [("a", "t-0001"), ("b", "t-0002")] {
        let claiming = Call {
            arguments: Arguments::default().with("task", task),
            ..named(&setting, agent, NOW)
        };
        perform(&NEXT, &claiming)?;
    }
    let adding = Call {
        arguments: Arguments::default()
            .with("kind", "finding")
            .with("title", "Header rows repeat"),
        ..named(&setting, "a", NOW + MINUTE)
    };
    perform(&ADD, &adding)?;
    write(&site, |ledger| {
        for task in ["t-0001", "t-0002"] {
            let late = Checkpoint {
                seq: 99,
                late: true,
                ..checkpoint(task, "c", "parsed it twice")
            };
            ledger.insert_checkpoint(&late)?;
        }
        Ok(())
    })?;
    let text = perform(&ORIENT, &named(&setting, "a", NOW + 2 * MINUTE))?;
    assert!(
        text.contains("fence 1\n           recorded during t-0001: 1 finding (hypha show t-0001)\n"),
        "{text}"
    );
    assert!(!text.contains("parsed it twice"), "{text}");
    assert!(text.contains("OTHERS     b on t-0002 · claimed 2 min ago\n"), "{text}");
    Ok(())
}
