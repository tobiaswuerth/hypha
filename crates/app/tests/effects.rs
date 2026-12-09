mod acts;
mod common;

use std::error::Error;

use acts::{act, added, stored};
use common::{NOW, claim, named, project, seed};
use hypha_app::{ADD, Arguments, ORIENT, Setting, perform};
use hypha_domain::answers::Code;
use hypha_domain::ids::mint;
use hypha_domain::kinds::Kind;
use hypha_domain::relations::Relation;
use hypha_domain::statuses::Status;
use hypha_domain::values::{Link, Node, Operation};
use hypha_store::{find, read, write};

fn at(id: &str, kind: Kind, status: Status, area: &str, title: &str) -> Node {
    Node {
        status,
        area: area.to_owned(),
        ..Node::new(id, kind, title)
    }
}

fn link(setting: &Setting, source: &str, relation: Relation, target: &str) -> Result<(), Box<dyn Error>> {
    let site = find(&setting.directory)?;
    write(&site, |ledger| ledger.insert_link(&Link::new(source, relation, target)))?;
    Ok(())
}

fn refs(items: &[&str]) -> Arguments {
    let refs: Vec<String> = items.iter().map(|&item| item.to_owned()).collect();
    Arguments::default().with("refs", refs)
}

#[test]
fn superseding_marks_what_derives_from_the_old_node_and_tells_its_author_and_holder() -> Result<(), Box<dyn Error>> {
    let setting = project("superseding")?;
    for node in [
        at(
            "f-0001",
            Kind::Finding,
            Status::Stated,
            "ingest",
            "Spans need ruling lines",
        ),
        at("t-0001", Kind::Task, Status::Open, "ingest", "Parse spans"),
        at("f-0002", Kind::Finding, Status::Stated, "ingest", "Spans parse"),
        at("q-0001", Kind::Question, Status::Answered, "", "What marks a span?"),
    ] {
        seed(&setting, node, "b")?;
    }
    link(&setting, "t-0001", Relation::DerivedFrom, "f-0001")?;
    link(&setting, "f-0002", Relation::DerivedFrom, "t-0001")?;
    link(&setting, "f-0001", Relation::Answers, "q-0001")?;
    claim(&setting, "t-0001", "c", 0, NOW + 600)?;
    perform(&ORIENT, &named(&setting, "b", NOW))?;
    perform(&ORIENT, &named(&setting, "c", NOW))?;
    let call = named(&setting, "a", NOW);
    let more = refs(&["src/b.rs#L4"]).with("supersedes", "f-0001");
    let answer = act(
        &ADD,
        &call,
        more.with("kind", "finding").with("title", "Spans need lines or gaps"),
    )?;
    let new = mint(Kind::Finding, 3, 0, 0)?;
    let cause = format!("f-0001 was superseded by {new}");
    assert!(answer.contains(&format!(
        "\neffects    f-0001 superseded by {new}\n           marked for review: f-0002, q-0001, t-0001 ({cause})\n"
    )));
    assert_eq!(stored(&setting, "f-0001")?.status, Status::Superseded);
    for id in ["f-0002", "q-0001", "t-0001"] {
        assert!(stored(&setting, id)?.review, "{id}");
    }
    assert!(!stored(&setting, &new)?.review);
    let site = find(&setting.directory)?;
    let history = read(&site, |ledger| ledger.history("t-0001"))?;
    let last = history.last().ok_or("no history")?;
    assert_eq!(
        (last.operation, last.detail.as_str()),
        (Operation::Review, cause.as_str())
    );
    let told = perform(&ORIENT, &named(&setting, "b", NOW + 1))?;
    assert!(told.contains(&format!("! f-0001 superseded by a: {new} takes its place")));
    let held = perform(&ORIENT, &named(&setting, "c", NOW + 1))?;
    assert!(held.contains(&format!("! t-0001 marked for review by a: {cause}")));
    Ok(())
}

#[test]
fn a_new_summary_supersedes_every_current_summary_of_its_area_and_no_other() -> Result<(), Box<dyn Error>> {
    let setting = project("summaries")?;
    for node in [
        at(
            "s-0001",
            Kind::Summary,
            Status::Current,
            "ingest",
            "Where ingest stands",
        ),
        at(
            "s-0002",
            Kind::Summary,
            Status::Current,
            "ingest/pdf",
            "Where ingest stands for pdf",
        ),
        at(
            "s-0003",
            Kind::Summary,
            Status::Superseded,
            "ingest",
            "Where ingest stood",
        ),
    ] {
        seed(&setting, node, "b")?;
    }
    let call = named(&setting, "a", NOW);
    let summary = added(
        &call,
        "summary",
        "Where ingest stands",
        Arguments::default().with("area", "ingest"),
    )?;
    let statuses = ["s-0001", "s-0002", "s-0003"].map(|id| stored(&setting, id).map(|node| node.status).ok());
    assert_eq!(
        statuses,
        [
            Some(Status::Superseded),
            Some(Status::Current),
            Some(Status::Superseded)
        ]
    );
    let site = find(&setting.directory)?;
    let links = read(&site, |ledger| ledger.links(&summary))?;
    let made: Vec<(Relation, &str)> = links
        .iter()
        .map(|(link, _)| (link.relation, link.target.as_str()))
        .collect();
    assert_eq!(made, [(Relation::Supersedes, "s-0001")]);
    let again = Arguments::default().with("area", "ingest");
    let answer = act(
        &ADD,
        &call,
        again.with("kind", "summary").with("title", "Where ingest stands"),
    )?;
    assert!(answer.contains(&format!("\neffects    {summary} superseded by ")));
    assert!(!answer.contains("similar"));
    assert_eq!(stored(&setting, &summary)?.status, Status::Superseded);
    Ok(())
}

#[test]
fn answering_an_open_question_answers_it_and_a_settled_one_stays() -> Result<(), Box<dyn Error>> {
    let setting = project("answering")?;
    seed(&setting, Node::new("q-0001", Kind::Question, "Which parser?"), "b")?;
    seed(
        &setting,
        at("q-0002", Kind::Question, Status::Dropped, "", "Which font?"),
        "b",
    )?;
    let call = named(&setting, "a", NOW);
    let answering = refs(&["src/a.rs#L1"]).with("link", vec!["answers:q-0001".to_owned()]);
    let answer = act(
        &ADD,
        &call,
        answering.with("kind", "finding").with("title", "Camelot parses best"),
    )?;
    assert!(answer.contains("\neffects    q-0001 answered\n"));
    assert_eq!(stored(&setting, "q-0001")?.status, Status::Answered);
    let site = find(&setting.directory)?;
    let history = read(&site, |ledger| ledger.history("q-0001"))?;
    let new = mint(Kind::Finding, 3, 0, 0)?;
    let detail = format!("open -> answered: {new} answers it");
    assert_eq!(
        history.last().map(|change| (change.operation, change.detail.as_str())),
        Some((Operation::Status, detail.as_str()))
    );
    let kept = refs(&["src/a.rs#L2"]).with("link", vec!["answers:q-0002".to_owned()]);
    let answer = act(
        &ADD,
        &call,
        kept.with("kind", "finding").with("title", "Fonts do not matter"),
    )?;
    assert!(answer.contains("\neffects    q-0002 stays dropped\n"));
    Ok(())
}

#[test]
fn deriving_from_a_withdrawn_node_marks_the_new_one_and_names_the_successor() -> Result<(), Box<dyn Error>> {
    let setting = project("withdrawn")?;
    for node in [
        at(
            "f-0001",
            Kind::Finding,
            Status::Superseded,
            "",
            "Spans need ruling lines",
        ),
        at("f-0002", Kind::Finding, Status::Retracted, "", "Fonts break spans"),
        at("f-0003", Kind::Finding, Status::Stated, "", "Spans need lines or gaps"),
    ] {
        seed(&setting, node, "b")?;
    }
    link(&setting, "f-0003", Relation::Supersedes, "f-0001")?;
    seed(
        &setting,
        at("g-0001", Kind::Goal, Status::Open, "", "Spans parse"),
        "human",
    )?;
    let call = named(&setting, "a", NOW);
    let from = |id: &str| refs(&["src/a.rs#L1"]).with("from", vec![id.to_owned()]);
    let answer = act(
        &ADD,
        &call,
        from("f-0001")
            .with("kind", "task")
            .with("title", "Parse spans")
            .with("parent", "g-0001")
            .with("criterion", "spans parse"),
    )?;
    let task = mint(Kind::Task, 3, 0, 0)?;
    assert!(answer.contains(&format!(
        "\neffects    {task} marked for review: derives from f-0001, superseded by f-0003: derive from f-0003 instead\n"
    )));
    let marked = stored(&setting, &task)?;
    assert_eq!((marked.review, marked.version), (true, 2));
    let answer = act(
        &ADD,
        &call,
        from("f-0002").with("kind", "decision").with("title", "Use fonts"),
    )?;
    let decision = mint(Kind::Decision, 3, 0, 0)?;
    assert!(answer.contains(&format!(
        "\neffects    {decision} marked for review: derives from f-0002, which is retracted\n"
    )));
    let refused = act(
        &ADD,
        &call,
        from("f-0003")
            .with("kind", "finding")
            .with("title", "Header rows")
            .with("supersedes", "f-0001"),
    );
    assert_eq!(
        refused
            .err()
            .map(|failure| (failure.code, failure.message.lines().next().map(str::to_owned))),
        Some((
            Code::Refused,
            Some("f-0001 is superseded by f-0003 already: supersede f-0003 instead".to_owned())
        ))
    );
    Ok(())
}

#[test]
fn an_answer_alike_in_words_to_an_answer_of_another_question_is_added() -> Result<(), Box<dyn Error>> {
    let setting = project("answers")?;
    seed(&setting, Node::new("q-0001", Kind::Question, "Accept cards?"), "b")?;
    seed(&setting, Node::new("q-0002", Kind::Question, "Ship abroad?"), "b")?;
    let call = named(&setting, "a", NOW);
    let answer = |question: &str| {
        let decision = Arguments::default().with("kind", "decision").with("title", "Yes");
        decision.with("link", vec![format!("answers:{question}")])
    };
    act(&ADD, &call, answer("q-0001"))?;
    let second = act(&ADD, &call, answer("q-0002"))?;
    assert!(second.contains("\neffects    q-0002 answered\n"), "{second}");
    assert!(second.contains("similar"), "{second}");
    let unlinked = Arguments::default().with("kind", "decision").with("title", "Yes");
    assert_eq!(
        act(&ADD, &call, unlinked).err().map(|failure| failure.code),
        Some(Code::Similar)
    );
    Ok(())
}
