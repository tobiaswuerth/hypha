mod acts;
mod common;

use std::error::Error;

use acts::{act, added, stored};
use common::{NOW, claim, named, project, seed};
use hypha_app::{ADD, Arguments, Call};
use hypha_domain::answers::Code;
use hypha_domain::ids::mint;
use hypha_domain::kinds::Kind;
use hypha_domain::statuses::Status;
use hypha_domain::values::{EVERYONE, Node, Operation};
use hypha_store::{Filter, find, read};

fn list(items: &[&str]) -> Vec<String> {
    items.iter().map(|&item| item.to_owned()).collect()
}

fn titled(kind: &str, title: &str) -> Arguments {
    Arguments::default().with("kind", kind).with("title", title)
}

fn placed(id: &str, kind: Kind, area: &str, title: &str) -> Node {
    Node {
        area: area.to_owned(),
        ..Node::new(id, kind, title)
    }
}

#[test]
fn a_node_is_added_with_its_fields_and_answered_with_its_version() -> Result<(), Box<dyn Error>> {
    let setting = project("adding")?;
    seed(&setting, placed("g-0001", Kind::Goal, "", "Tables load"), "human")?;
    let more = Arguments::default()
        .with("parent", "g-0001")
        .with("body", " Start with the header. ")
        .with("area", "/Ingest/PDF/")
        .with("criterion", "every fixture parses")
        .with("tags", list(&["PDF", "tables", "pdf"]))
        .with("refs", list(&["src/a.rs#L1"]))
        .with("priority", 1_i64);
    let answer = act(
        &ADD,
        &named(&setting, "a", NOW),
        more.with("kind", "task").with("title", "Parse tables"),
    )?;
    let id = mint(Kind::Task, 3, 0, 0)?;
    assert_eq!(
        answer,
        format!(
            "added {id} task open v1 p1 \"Parse tables\"\nlinked     part_of g-0001\nSINCE YOUR LAST CALL  \
             first call of a: what others change from now on shows here\n"
        )
    );
    let task = stored(&setting, &id)?;
    assert_eq!(
        (task.body.as_str(), task.area.as_str(), task.criterion.as_str()),
        ("Start with the header.", "ingest/pdf", "every fixture parses")
    );
    assert_eq!(
        (task.tags, task.refs),
        (list(&["pdf", "tables"]), list(&["src/a.rs#L1"]))
    );
    assert_eq!((task.author.as_str(), task.created_at, task.created_seq), ("a", NOW, 2));
    let site = find(&setting.directory)?;
    let history = read(&site, |ledger| ledger.history(&id))?;
    let operations: Vec<(Operation, &str)> = history
        .iter()
        .map(|change| (change.operation, change.actor.as_str()))
        .collect();
    assert_eq!(operations, [(Operation::Add, "a"), (Operation::Link, "a")]);
    Ok(())
}

#[test]
fn an_unnamed_caller_adds_as_the_human_and_hears_no_news() -> Result<(), Box<dyn Error>> {
    let setting = project("unnamed")?;
    let human = Call::new(setting.clone(), NOW, 5, Arguments::default());
    let goal = titled("goal", "Tables reach the warehouse").with("criterion", "every table loads");
    let answer = act(&ADD, &human, goal)?;
    let id = mint(Kind::Goal, 5, 0, 0)?;
    assert_eq!(
        answer,
        format!("added {id} goal open v1 p2 \"Tables reach the warehouse\"\n")
    );
    assert_eq!(stored(&setting, &id)?.author, "human");
    Ok(())
}

#[test]
fn a_node_added_while_holding_one_claim_derives_from_it_and_takes_its_area() -> Result<(), Box<dyn Error>> {
    let setting = project("defaults")?;
    seed(
        &setting,
        placed("t-0001", Kind::Task, "ingest", "Parse tables"),
        "human",
    )?;
    seed(&setting, placed("t-0002", Kind::Task, "eval", "Score tables"), "human")?;
    claim(&setting, "t-0001", "a", 0, NOW + 600)?;
    let call = named(&setting, "a", NOW);
    let more = Arguments::default().with("refs", list(&["src/a.rs#L1"]));
    let answer = act(
        &ADD,
        &call,
        more.with("kind", "finding").with("title", "Spans need lines"),
    )?;
    assert!(
        answer.contains("\nfrom your claim t-0001: derived_from t-0001, area ingest\nlinked     derived_from t-0001\n")
    );
    let id = mint(Kind::Finding, 3, 0, 0)?;
    assert_eq!(stored(&setting, &id)?.area, "ingest");
    let given = Arguments::default()
        .with("area", "eval")
        .with("from", list(&["t-0002"]));
    let other = added(&call, "decision", "Use ruling lines", given)?;
    assert_eq!(stored(&setting, &other)?.area, "eval");
    let site = find(&setting.directory)?;
    let links = read(&site, |ledger| ledger.links(&other))?;
    let targets: Vec<&str> = links.iter().map(|(link, _)| link.target.as_str()).collect();
    assert_eq!(targets, ["t-0002"]);
    claim(&setting, "t-0002", "a", 0, NOW + 600)?;
    let unplaced = added(&call, "question", "Which parser?", Arguments::default())?;
    assert_eq!(stored(&setting, &unplaced)?.area, "");
    assert_eq!(read(&site, |ledger| ledger.links(&unplaced))?, Vec::new());
    Ok(())
}

#[test]
fn a_strong_similar_node_refuses_unless_distinct_and_weaker_ones_are_listed() -> Result<(), Box<dyn Error>> {
    let setting = project("similar")?;
    seed(
        &setting,
        placed("f-0001", Kind::Finding, "ingest", "Spans need ruling lines"),
        "b",
    )?;
    let retracted = Node {
        status: Status::Retracted,
        ..Node::new("f-0002", Kind::Finding, "Cells need ruling lines")
    };
    seed(&setting, retracted, "b")?;
    seed(&setting, placed("g-0001", Kind::Goal, "", "Tables load"), "human")?;
    let call = named(&setting, "a", NOW);
    let refused = act(&ADD, &call, titled("finding", "Spans need ruling lines!")).err();
    let expected = "not added: f-0001 \"Spans need ruling lines\" is similar: update or link f-0001, or add again \
                    with --distinct";
    assert_eq!(
        refused.map(|failure| (failure.code, failure.message.lines().next().map(str::to_owned))),
        Some((Code::Similar, Some(expected.to_owned())))
    );
    let distinct = titled("finding", "Spans need ruling lines").with("distinct", true);
    let answer = act(&ADD, &call, distinct)?;
    assert!(answer.contains("\nsimilar    f-0001 finding stated ingest \"Spans need ruling lines\"\n"));
    let weaker = act(
        &ADD,
        &call,
        titled("task", "Ruling lines in cells")
            .with("criterion", "cells keep their lines")
            .with("parent", "g-0001"),
    )?;
    assert!(weaker.contains("\nsimilar    f-0001 finding stated ingest \"Spans need ruling lines\"\n"));
    assert!(!weaker.contains("f-0002"));
    let cells = added(&call, "finding", "Cells need ruling lines", Arguments::default())?;
    assert_eq!(stored(&setting, &cells)?.status, Status::Stated);
    Ok(())
}

#[test]
fn a_node_it_links_to_is_neither_refused_nor_listed_as_similar() -> Result<(), Box<dyn Error>> {
    let setting = project("linked")?;
    seed(
        &setting,
        placed("f-0001", Kind::Finding, "ingest", "Spans need ruling lines"),
        "b",
    )?;
    seed(
        &setting,
        placed("q-0001", Kind::Question, "ingest", "Where do pages break?"),
        "b",
    )?;
    let call = named(&setting, "a", NOW);
    let related = titled("finding", "Spans need ruling lines").with("link", list(&["relates:f-0001"]));
    let answer = act(&ADD, &call, related)?;
    assert!(answer.contains("\nlinked     relates f-0001\n"));
    assert!(!answer.contains("similar"));
    let answered = titled("decision", "Pages break at tables").with("link", list(&["answers:q-0001"]));
    let decided = act(&ADD, &call, answered)?;
    assert!(decided.contains("\neffects    q-0001 answered\n"));
    assert!(!decided.contains("q-0001 question"));
    let unlinked = act(&ADD, &call, titled("decision", "Pages break at figures"))?;
    assert!(unlinked.contains("q-0001 question answered ingest \"Where do pages break?\""));
    Ok(())
}

#[test]
fn a_question_or_hint_goes_to_a_known_agent_the_human_or_all() -> Result<(), Box<dyn Error>> {
    let setting = project("recipients")?;
    let call = named(&setting, "a", NOW);
    let asked = added(
        &call,
        "question",
        "Which parser?",
        Arguments::default().with("to", "human"),
    )?;
    assert_eq!(stored(&setting, &asked)?.recipient, "human");
    let hint = added(&call, "hint", "Parse first", Arguments::default())?;
    assert_eq!(stored(&setting, &hint)?.recipient, EVERYONE);
    let to_a = added(&call, "hint", "Parse second", Arguments::default().with("to", "a"))?;
    assert_eq!(stored(&setting, &to_a)?.recipient, "a");
    let awaited = act(&ADD, &call, titled("question", "Which cells?").with("to", "zed"))?;
    let asked = awaited
        .strip_prefix("added ")
        .and_then(|rest| rest.split_whitespace().next())
        .ok_or("no id in the answer")?;
    let warned = format!(
        "\n! zed has not called yet: it gets {asked} when it first calls, or hypha update {asked} --to <name> sends \
         it to one of a, all, human\n"
    );
    assert!(awaited.contains(&warned), "{awaited}");
    assert!(!act(&ADD, &call, titled("hint", "Parse third").with("to", "a"))?.contains("has not called yet"));
    let malformed = act(&ADD, &call, titled("question", "Which rows?").with("to", "new agent")).err();
    assert_eq!(
        malformed.map(|failure| (failure.code, failure.message.lines().next().map(str::to_owned))),
        Some((
            Code::Argument,
            Some(
                "\"new agent\" is no agent's name: send it to one of a, all, human, or to an agent yet to call by \
                 its HYPHA_AGENT"
                    .to_owned()
            )
        ))
    );
    Ok(())
}

#[test]
fn links_come_from_parent_from_after_blocks_and_link_items() -> Result<(), Box<dyn Error>> {
    let setting = project("linking")?;
    for node in [
        Node::new("g-0001", Kind::Goal, "Tables reach the warehouse"),
        Node::new("t-0001", Kind::Task, "Read the sheets"),
        Node::new("t-0002", Kind::Task, "Load the warehouse"),
        Node::new("f-0001", Kind::Finding, "Sheets hold merged cells"),
    ] {
        seed(&setting, node, "human")?;
    }
    let call = named(&setting, "a", NOW);
    let more = titled("task", "Merge cells")
        .with("criterion", "merged cells load")
        .with("parent", "g-0001")
        .with("after", list(&["t-0001"]))
        .with("blocks", list(&["t-0002"]))
        .with("link", list(&["relates:f-0001:context"]));
    let answer = act(&ADD, &call, more)?;
    assert!(answer.contains(
        "\nlinked     blocks t-0002\n           part_of g-0001\n           relates f-0001 (context)\n           \
         after t-0001\n"
    ));
    let merge = mint(Kind::Task, 3, 0, 0)?;
    let site = find(&setting.directory)?;
    let blockers: Vec<String> = read(&site, |ledger| ledger.blockers(&merge))?
        .into_iter()
        .map(|node| node.id)
        .collect();
    assert_eq!(blockers, ["t-0001"]);
    let closing = titled("task", "Close the loop")
        .with("criterion", "the loop closes")
        .with("parent", "g-0001")
        .with("blocks", list(&["t-0001"]))
        .with("after", list(&["t-0002"]));
    let refused = act(&ADD, &call, closing).err();
    let (code, message) = refused.map(|failure| (failure.code, failure.message)).unzip();
    assert_eq!(code, Some(Code::Refused));
    let message = message.unwrap_or_default();
    assert!(message.contains(&format!(
        "blocks t-0001, t-0001 blocks {merge}, {merge} blocks t-0002: a task waits for what blocks it"
    )));
    assert!(message.contains("would close a cycle of waiting"), "{message}");
    let loops = read(&site, |ledger| ledger.search("loop", &Filter::default()))?;
    assert_eq!(loops.nodes, Vec::new());
    Ok(())
}

#[test]
fn a_link_to_a_missing_node_refuses_and_keeps_nothing() -> Result<(), Box<dyn Error>> {
    let setting = project("missing")?;
    let call = named(&setting, "a", NOW);
    let refused = act(&ADD, &call, titled("finding", "Spans").with("from", list(&["t-zzzz"]))).err();
    assert_eq!(
        refused.map(|failure| (failure.code, failure.message.lines().next().map(str::to_owned))),
        Some((
            Code::Missing,
            Some("no node t-zzzz: find its id with hypha find".to_owned())
        ))
    );
    let site = find(&setting.directory)?;
    assert_eq!(read(&site, |ledger| ledger.nodes(&Filter::default()))?, Vec::new());
    let item = act(&ADD, &call, titled("finding", "Spans").with("link", list(&["f-1"]))).err();
    assert_eq!(item.map(|failure| failure.code), Some(Code::Argument));
    Ok(())
}

#[test]
fn warnings_name_missing_evidence_a_new_area_and_no_area() -> Result<(), Box<dyn Error>> {
    let setting = project("warnings")?;
    seed(
        &setting,
        placed("f-0001", Kind::Finding, "ingest/pdf", "Sheets hold merged cells"),
        "b",
    )?;
    let call = named(&setting, "a", NOW);
    let finding = act(
        &ADD,
        &call,
        titled("finding", "Scores drop on scans").with("area", "eval"),
    )?;
    let id = mint(Kind::Finding, 3, 0, 0)?;
    assert!(finding.contains(&format!(
        "\n! no evidence yet: add it with hypha update {id} --refs <file#L10-20>\n! new area eval, beside ingest/pdf: if \
         you meant one of those, hypha update {id} --area <area>\n"
    )));
    let goal = Node {
        criterion: "every table loads".to_owned(),
        ..Node::new("g-0001", Kind::Goal, "Tables load")
    };
    seed(&setting, goal, "human")?;
    let known = titled("task", "Parse scans")
        .with("area", "ingest")
        .with("parent", "g-0001")
        .with("criterion", "scans parse");
    let known = act(&ADD, &call, known)?;
    assert!(!known.contains("! "), "{known}");
    let task = mint(Kind::Task, 3, 0, 1)?;
    let unplaced = act(
        &ADD,
        &call,
        titled("task", "Load the warehouse")
            .with("criterion", "rows arrive")
            .with("parent", "g-0001"),
    )?;
    assert!(unplaced.contains(&format!(
        "\n! no area: hypha update {task} --area <area> puts it on the map\n"
    )));
    let derived = titled("finding", "Spans break the parser").with("from", list(&["f-0001"]));
    let evident = act(&ADD, &call, derived.with("area", "ingest/pdf"))?;
    assert!(!evident.contains("! "));
    let goal = act(
        &ADD,
        &call,
        titled("goal", "Tables reach the warehouse")
            .with("criterion", "rows arrive")
            .with("parent", "g-0001"),
    )?;
    assert!(!goal.contains("! "), "{goal}");
    Ok(())
}

#[test]
fn a_taken_id_is_tried_again_until_none_is_left() -> Result<(), Box<dyn Error>> {
    let setting = project("ids")?;
    seed(&setting, placed("g-0001", Kind::Goal, "", "Tables load"), "human")?;
    let call = Call {
        entropy: 11,
        ..named(&setting, "a", NOW)
    };
    seed(
        &setting,
        Node::new(&mint(Kind::Task, 11, 0, 0)?, Kind::Task, "Taken"),
        "b",
    )?;
    let next = added(
        &call,
        "task",
        "Parse tables",
        Arguments::default()
            .with("distinct", true)
            .with("parent", "g-0001")
            .with("criterion", "tables parse"),
    )?;
    assert_eq!(next, mint(Kind::Task, 11, 0, 1)?);
    for attempt in 2..8 {
        let id = mint(Kind::Task, 11, 0, attempt)?;
        seed(&setting, Node::new(&id, Kind::Task, "Taken"), "b")?;
    }
    let exhausted = act(
        &ADD,
        &call,
        titled("task", "Parse cells")
            .with("criterion", "cells parse")
            .with("parent", "g-0001"),
    )
    .err();
    assert_eq!(
        exhausted.map(|failure| (failure.code, failure.message.lines().next().map(str::to_owned))),
        Some((Code::Exists, Some("no free id: run the command again".to_owned())))
    );
    Ok(())
}
