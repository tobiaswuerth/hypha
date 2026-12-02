mod acts;
mod common;

use std::error::Error;

use acts::{act, added, stored};
use common::{NOW, claim, named, project, seed};
use hypha_app::{Arguments, CHECKPOINT, CONCLUDE, Call, NEXT, Setting, perform};
use hypha_domain::answers::{Code, Failure};
use hypha_domain::kinds::Kind;
use hypha_domain::relations::Relation;
use hypha_domain::statuses::Status;
use hypha_domain::values::{Link, Node, Operation};
use hypha_domain::work::UNNAMED_CLAIM;
use hypha_store::{find, read, write};

fn first<T>(outcome: Result<T, Failure>) -> Option<(Code, String)> {
    outcome.err().map(|failure| {
        (
            failure.code,
            failure.message.lines().next().unwrap_or_default().to_owned(),
        )
    })
}

fn list(items: &[&str]) -> Vec<String> {
    items.iter().map(|&item| item.to_owned()).collect()
}

fn graph(setting: &Setting) -> Result<(), Box<dyn Error>> {
    let nodes = [
        Node::new("g-0001", Kind::Goal, "Tables load"),
        Node {
            area: "ingest".to_owned(),
            ..Node::new("t-0001", Kind::Task, "Parse tables")
        },
        Node::new("t-0002", Kind::Task, "Merge cells"),
        Node::new("hy-0001", Kind::Hypothesis, "Lines mark spans"),
        Node {
            refs: list(&["src/b.rs#L2"]),
            ..Node::new("f-0009", Kind::Finding, "Fonts break the parser")
        },
        Node::new("q-0001", Kind::Question, "Which charts?"),
        Node::new("t-0008", Kind::Task, "Write the report"),
        Node::new("g-0002", Kind::Goal, "The report ships"),
        Node::new("t-0009", Kind::Task, "Draw the charts"),
    ];
    for node in nodes {
        seed(setting, node, "human")?;
    }
    let links = [
        Link::new("t-0001", Relation::PartOf, "g-0001"),
        Link::new("t-0001", Relation::Blocks, "t-0002"),
        Link::new("t-0001", Relation::Tests, "hy-0001"),
        Link::new("t-0001", Relation::Blocks, "t-0008"),
        Link::new("q-0001", Relation::Blocks, "t-0008"),
        Link::new("t-0001", Relation::PartOf, "g-0002"),
        Link::new("t-0009", Relation::PartOf, "g-0002"),
    ];
    let site = find(&setting.directory)?;
    write(&site, |ledger| {
        for link in &links {
            ledger.insert_link(link)?;
        }
        Ok(())
    })?;
    Ok(())
}

fn claimed(setting: &Setting, agent: &str) -> Result<Call, Box<dyn Error>> {
    let call = named(setting, agent, NOW);
    act(&NEXT, &call, Arguments::default().with("task", "t-0001"))?;
    Ok(call)
}

#[test]
fn concluding_records_the_findings_and_says_what_became_ready_tested_and_complete() -> Result<(), Box<dyn Error>> {
    let setting = project("concluding")?;
    graph(&setting)?;
    let call = claimed(&setting, "a")?;
    let spans = added(&call, "finding", "Spans need ruling lines", Arguments::default())?;
    let given = Arguments::default()
        .with("finding", list(&["Tables need ruling lines"]))
        .with("refs", list(&["src/a.rs#L10-20"]))
        .with("findings", list(&[spans.as_str(), "f-0009"]))
        .with("done", "parsed every fixture");
    let answer = act(&CONCLUDE, &call, given)?;
    assert!(
        answer.starts_with(
            "concluded t-0001 task done v3 p2 \"Parse tables\"\nsaved checkpoint 1 of t-0001\nfindings   f-"
        )
    );
    let expected = [
        "finding stated ingest \"Tables need ruling lines\"\n".to_owned(),
        format!("           {spans} finding stated ingest \"Spans need ruling lines\"\n"),
        "           f-0009 finding stated \"Fonts break the parser\"\n".to_owned(),
        "ready now  t-0002 task open \"Merge cells\"\n".to_owned(),
        "tests      hy-0001 hypothesis open \"Lines mark spans\": hypha update hy-0001 --status supported".to_owned(),
        "goals      g-0001 goal open \"Tables load\": all its tasks are settled".to_owned(),
        format!("! no evidence yet: add it with hypha update {spans} --refs <file#L10-20>\n"),
    ];
    for part in &expected {
        assert!(answer.contains(part.as_str()), "{part} in {answer}");
    }
    assert!(!answer.contains("t-0008") && !answer.contains("g-0002"), "{answer}");
    let task = stored(&setting, "t-0001")?;
    assert_eq!((task.status, task.claim, task.fence), (Status::Done, None, 1));
    let site = find(&setting.directory)?;
    let derived = read(&site, |ledger| {
        let links = ledger.links("t-0001")?;
        Ok(links
            .iter()
            .filter(|(link, _)| link.relation == Relation::DerivedFrom && link.target == "t-0001")
            .map(|(_, node)| (node.title.clone(), node.area.clone(), node.refs.clone()))
            .collect::<Vec<_>>())
    })?;
    assert_eq!(derived.len(), 3);
    assert!(derived.contains(&(
        "Tables need ruling lines".to_owned(),
        "ingest".to_owned(),
        list(&["src/a.rs#L10-20"])
    )));
    let history = read(&site, |ledger| ledger.history("t-0001"))?;
    let last = history.last().map(|change| (change.operation, change.detail.as_str()));
    assert_eq!(last, Some((Operation::Conclude, "claimed -> done")));
    Ok(())
}

#[test]
fn nothing_found_becomes_a_finding_and_a_dropped_task_frees_what_it_blocked() -> Result<(), Box<dyn Error>> {
    let setting = project("nothing")?;
    graph(&setting)?;
    let call = claimed(&setting, "a")?;
    let given = Arguments::default()
        .with("nothing", " the fixtures are gone ")
        .with("drop", true)
        .with("task", "t-0001");
    let answer = act(&CONCLUDE, &call, given)?;
    assert!(answer.starts_with("dropped t-0001 task dropped v3 p2 \"Parse tables\"\nfindings   f-"));
    assert!(answer.contains(" finding stated ingest \"No result: the fixtures are gone\"\n"));
    assert!(answer.contains("ready now  t-0002 task open \"Merge cells\"\n"));
    assert!(!answer.contains("tests "));
    assert_eq!(stored(&setting, "t-0001")?.status, Status::Dropped);
    Ok(())
}

#[test]
fn a_conclusion_needs_a_finding_one_ending_and_current_findings() -> Result<(), Box<dyn Error>> {
    let setting = project("grounding")?;
    graph(&setting)?;
    let retracted = Node {
        status: Status::Retracted,
        ..Node::new("f-0002", Kind::Finding, "Spans need lines")
    };
    seed(&setting, retracted, "human")?;
    let unnamed = Call::new(setting.clone(), NOW, 3, Arguments::default().with("nothing", "x"));
    assert_eq!(
        first(perform(&CONCLUDE, &unnamed)),
        Some((Code::Refused, UNNAMED_CLAIM.to_owned()))
    );
    let call = claimed(&setting, "a")?;
    let refusals = [
        (Arguments::default(), Code::Refused, "concluding t-0001 needs a finding"),
        (
            Arguments::default().with("drop", true).with("release", true),
            Code::Argument,
            "--drop and --release exclude each other",
        ),
        (
            Arguments::default()
                .with("nothing", "x")
                .with("finding", list(&["Spans"])),
            Code::Argument,
            "--nothing says there is no finding",
        ),
        (
            Arguments::default().with("findings", list(&["f-0002"])),
            Code::Refused,
            "f-0002 is no current finding, decision or summary (retracted finding)",
        ),
        (
            Arguments::default().with("findings", list(&["t-0002"])),
            Code::Refused,
            "t-0002 is no current finding, decision or summary (open task)",
        ),
    ];
    for (given, code, start) in refusals {
        let refused = first(act(&CONCLUDE, &call, given));
        assert_eq!(refused.as_ref().map(|(found, _)| *found), Some(code), "{start}");
        assert!(
            refused.is_some_and(|(_, message)| message.starts_with(start)),
            "{start}"
        );
    }
    assert_eq!(stored(&setting, "t-0001")?.status, Status::Claimed);
    Ok(())
}

#[test]
fn a_release_needs_a_checkpoint_since_the_claim_and_hands_the_task_back_open() -> Result<(), Box<dyn Error>> {
    let setting = project("releasing")?;
    graph(&setting)?;
    let call = claimed(&setting, "a")?;
    let release = || Arguments::default().with("release", true);
    let refused = first(act(&CONCLUDE, &call, release()));
    assert!(refused.is_some_and(|(code, message)| {
        code == Code::Refused && message.starts_with("releasing t-0001 needs a checkpoint since it was claimed")
    }));
    let answer = act(&CONCLUDE, &call, release().with("remaining", "merge the cells"))?;
    assert_eq!(
        answer.lines().take(2).collect::<Vec<&str>>(),
        [
            "released t-0001 task open v3 p2 \"Parse tables\"",
            "saved checkpoint 1 of t-0001"
        ]
    );
    assert!(!answer.contains("ready now"));
    let site = find(&setting.directory)?;
    let history = read(&site, |ledger| ledger.history("t-0001"))?;
    let last = history.last().map(|change| (change.operation, change.detail.as_str()));
    assert_eq!(last, Some((Operation::Release, "claimed -> open")));
    let again = claimed(&setting, "b")?;
    act(&CHECKPOINT, &again, Arguments::default().with("done", "merged half"))?;
    let handed = act(&CONCLUDE, &again, release())?;
    assert!(
        handed.starts_with("released t-0001 task open v5 p2 \"Parse tables\"\n"),
        "{handed}"
    );
    assert_eq!(stored(&setting, "t-0001")?.fence, 2);
    Ok(())
}

#[test]
fn the_old_owner_cannot_conclude_after_a_takeover_and_keeps_its_checkpoint() -> Result<(), Box<dyn Error>> {
    let setting = project("overtaken")?;
    graph(&setting)?;
    let call = claimed(&setting, "a")?;
    seed(&setting, Node::new("t-0003", Kind::Task, "Load the warehouse"), "human")?;
    claim(&setting, "t-0003", "c", 0, NOW + 600)?;
    act(
        &NEXT,
        &named(&setting, "human", NOW + 60),
        Arguments::default().with("task", "t-0001"),
    )?;
    let late = Arguments::default()
        .with("task", "t-0001")
        .with("finding", list(&["Tables need lines"]))
        .with("uncertain", "the merged cells");
    let refused = first(act(&CONCLUDE, &call, late));
    assert!(refused.is_some_and(|(code, message)| {
        code == Code::Refused
            && message.starts_with("t-0001 is no longer yours: human holds it with fence 2; your checkpoint")
    }));
    let site = find(&setting.directory)?;
    let checkpoints = read(&site, |ledger| ledger.checkpoints("t-0001"))?;
    let kept: Vec<(&str, bool)> = checkpoints
        .iter()
        .map(|checkpoint| (checkpoint.uncertain.as_str(), checkpoint.late))
        .collect();
    assert_eq!(kept, [("the merged cells", true)]);
    assert_eq!(stored(&setting, "t-0001")?.status, Status::Claimed);
    let foreign = Arguments::default().with("task", "t-0003").with("nothing", "not mine");
    assert_eq!(
        first(act(&CONCLUDE, &call, foreign)),
        Some((
            Code::Refused,
            "t-0003 is not claimed by you: c holds it with fence 1; claim a ready task with hypha next --claim"
                .to_owned()
        ))
    );
    Ok(())
}

#[test]
fn the_old_owner_without_a_task_hears_which_task_it_lost_and_keeps_its_notes() -> Result<(), Box<dyn Error>> {
    let setting = project("overtaken-untold")?;
    graph(&setting)?;
    let call = claimed(&setting, "a")?;
    act(
        &NEXT,
        &named(&setting, "human", NOW + 60),
        Arguments::default().with("task", "t-0001"),
    )?;
    let late = Arguments::default()
        .with("finding", list(&["Tables need lines"]))
        .with("done", "parsed the header");
    assert_eq!(
        first(act(&CONCLUDE, &call, late)),
        Some((
            Code::Refused,
            "t-0001 is no longer yours: human holds it with fence 2; your checkpoint is kept as a late one; keep \
             your findings with hypha add finding \"<title>\" --from t-0001"
                .to_owned()
        ))
    );
    let site = find(&setting.directory)?;
    let checkpoints = read(&site, |ledger| ledger.checkpoints("t-0001"))?;
    let kept: Vec<(&str, bool)> = checkpoints
        .iter()
        .map(|checkpoint| (checkpoint.done.as_str(), checkpoint.late))
        .collect();
    assert_eq!(kept, [("parsed the header", true)]);
    Ok(())
}

#[test]
fn a_retried_conclusion_hears_that_its_caller_concluded_the_task_already() -> Result<(), Box<dyn Error>> {
    let setting = project("retried")?;
    graph(&setting)?;
    let call = claimed(&setting, "a")?;
    let given = Arguments::default()
        .with("finding", list(&["Tables need lines"]))
        .with("done", "parsed the header");
    act(&CONCLUDE, &call, given.clone())?;
    let retried = given.with("task", "t-0001");
    assert_eq!(
        first(act(&CONCLUDE, &call, retried)),
        Some((
            Code::Refused,
            "t-0001 is done already, concluded by you: nothing to do; hypha show t-0001 lists its findings".to_owned()
        ))
    );
    let site = find(&setting.directory)?;
    let checkpoints = read(&site, |ledger| ledger.checkpoints("t-0001"))?;
    assert!(checkpoints.iter().all(|checkpoint| !checkpoint.late), "{checkpoints:?}");
    Ok(())
}

#[test]
fn a_summary_made_for_the_task_is_its_result_and_no_result_asks_for_nothing_more() -> Result<(), Box<dyn Error>> {
    let setting = project("summarising")?;
    graph(&setting)?;
    let call = claimed(&setting, "a")?;
    let summary = added(&call, "summary", "Ingest parses tables", Arguments::default())?;
    let cited = Arguments::default().with("findings", list(&[summary.as_str()]));
    let answer = act(&CONCLUDE, &call, cited)?;
    assert!(
        answer.contains(&format!(
            "findings   {summary} summary current ingest \"Ingest parses tables\"\n"
        )),
        "{answer}"
    );
    assert_eq!(stored(&setting, "t-0001")?.status, Status::Done);
    act(&NEXT, &call, Arguments::default().with("task", "t-0002"))?;
    let nothing = Arguments::default().with("nothing", "duplicate of another task");
    let empty = act(&CONCLUDE, &call, nothing)?;
    assert!(empty.contains("\"No result: duplicate of another task\"\n"), "{empty}");
    assert!(!empty.contains("no evidence"), "{empty}");
    Ok(())
}

#[test]
fn a_finding_or_a_reason_too_long_for_a_title_says_how_to_fit_it() -> Result<(), Box<dyn Error>> {
    let setting = project("lengthy")?;
    graph(&setting)?;
    let call = claimed(&setting, "a")?;
    let refusals = [
        (
            Arguments::default().with("nothing", "x".repeat(110)),
            "the reason for --nothing is one line of at most 109 characters",
        ),
        (
            Arguments::default().with("finding", list(&["y".repeat(121).as_str()])),
            "a finding given with --finding is one line of 1 to 120 characters: shorten it, or add it with hypha \
             add finding",
        ),
        (
            Arguments::default().with("finding", list(&["two\nlines"])),
            "a finding given with --finding is one line",
        ),
    ];
    for (given, start) in refusals {
        let refused = first(act(&CONCLUDE, &call, given));
        assert_eq!(refused.as_ref().map(|(code, _)| *code), Some(Code::Argument), "{start}");
        assert!(
            refused.is_some_and(|(_, message)| message.starts_with(start)),
            "{start}"
        );
    }
    assert_eq!(stored(&setting, "t-0001")?.status, Status::Claimed);
    Ok(())
}
