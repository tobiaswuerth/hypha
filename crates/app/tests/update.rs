mod acts;
mod common;

use std::error::Error;

use acts::{act, added, stored};
use common::{NOW, claim, named, project, seed};
use hypha_app::{Arguments, Call, UPDATE};
use hypha_domain::answers::{Code, Failure};
use hypha_domain::kinds::Kind;
use hypha_domain::relations::Relation;
use hypha_domain::statuses::Status;
use hypha_domain::values::{Link, Node, Operation};
use hypha_store::{find, read, write};

fn list(items: &[&str]) -> Vec<String> {
    items.iter().map(|&item| item.to_owned()).collect()
}

fn of(id: &str) -> Arguments {
    Arguments::default().with("id", id)
}

fn first<T>(outcome: Result<T, Failure>) -> Option<(Code, String)> {
    outcome.err().map(|failure| {
        (
            failure.code,
            failure.message.lines().next().unwrap_or_default().to_owned(),
        )
    })
}

#[test]
fn content_needs_the_version_read_and_a_stale_one_shows_the_node() -> Result<(), Box<dyn Error>> {
    let setting = project("versions")?;
    let task = Node {
        criterion: "every fixture parses".to_owned(),
        ..Node::new("t-0001", Kind::Task, "Parse tables")
    };
    seed(&setting, task, "b")?;
    let call = named(&setting, "a", NOW);
    let retitled = || of("t-0001").with("title", "Parse all tables");
    assert_eq!(
        first(act(&UPDATE, &call, retitled())),
        Some((
            Code::Argument,
            "changing the title of t-0001 needs --version: run hypha show t-0001 and pass the version it shows"
                .to_owned()
        ))
    );
    let ahead = act(&UPDATE, &call, retitled().with("version", 2_i64)).err();
    let message = ahead.map(|failure| (failure.code, failure.message)).unzip();
    assert_eq!(message.0, Some(Code::Conflict));
    assert!(message.1.unwrap_or_default().starts_with(
        "t-0001 has no v2 yet, it is at v1: read it below, then retry with --version 1\nt-0001 task open v1 p2 \
         \"Parse tables\"\ndone when  every fixture parses\nSINCE YOUR LAST CALL"
    ));
    let rewritten = retitled()
        .with("version", 1_i64)
        .with("body", " Start with the header. ");
    let answer = act(&UPDATE, &call, rewritten)?;
    assert!(answer.starts_with("updated t-0001 task open v2 p2 \"Parse all tables\"\nchanged title, body\n"));
    let site = find(&setting.directory)?;
    let history = read(&site, |ledger| ledger.history("t-0001"))?;
    assert_eq!(
        history.last().map(|change| (change.operation, change.detail.as_str())),
        Some((Operation::Edit, "title, body"))
    );
    assert_eq!(stored(&setting, "t-0001")?.body, "Start with the header.");
    Ok(())
}

#[test]
fn bookkeeping_needs_no_version_refs_are_added_and_tags_replaced() -> Result<(), Box<dyn Error>> {
    let setting = project("bookkeeping")?;
    let finding = Node {
        refs: list(&["src/a.rs#L1"]),
        tags: list(&["old"]),
        ..Node::new("f-0001", Kind::Finding, "Spans need ruling lines")
    };
    seed(&setting, finding, "b")?;
    let call = named(&setting, "a", NOW);
    let changes = of("f-0001")
        .with("refs", list(&["src/b.rs#L2", "src/a.rs#L1"]))
        .with("tags", list(&["Spans"]))
        .with("priority", 1_i64)
        .with("area", "Ingest")
        .with("to", "human");
    let answer = act(&UPDATE, &call, changes)?;
    assert!(answer.starts_with(
        "updated f-0001 finding stated v2 p1 \"Spans need ruling lines\"\nchanged area, tags, refs, priority, to\n"
    ));
    let updated = stored(&setting, "f-0001")?;
    assert_eq!(updated.refs, list(&["src/a.rs#L1", "src/b.rs#L2"]));
    assert_eq!((updated.tags, updated.area.as_str()), (list(&["spans"]), "ingest"));
    assert_eq!((updated.recipient.as_str(), updated.updated_at), ("human", NOW));
    act(&UPDATE, &call, of("f-0001").with("tags", Vec::<String>::new()))?;
    assert_eq!(stored(&setting, "f-0001")?.tags, Vec::<String>::new());
    seed(&setting, Node::new("t-0001", Kind::Task, "Parse tables"), "b")?;
    claim(&setting, "t-0001", "b", 0, NOW + 600)?;
    act(&UPDATE, &call, of("t-0001").with("priority", 3_i64))?;
    let held = stored(&setting, "t-0001")?;
    assert_eq!(
        (held.priority, held.claim.map(|claim| claim.owner)),
        (3, Some("b".to_owned()))
    );
    Ok(())
}

#[test]
fn content_a_kind_keeps_is_refused_and_a_hypothesis_takes_its_criterion_once() -> Result<(), Box<dyn Error>> {
    let setting = project("keeps")?;
    seed(
        &setting,
        Node::new("f-0001", Kind::Finding, "Spans need ruling lines"),
        "b",
    )?;
    seed(
        &setting,
        Node::new("hy-0001", Kind::Hypothesis, "Lines mark spans"),
        "b",
    )?;
    seed(&setting, Node::new("s-0001", Kind::Summary, "Where ingest stands"), "b")?;
    let call = named(&setting, "a", NOW);
    let body = of("f-0001").with("body", "More").with("version", 1_i64);
    assert_eq!(
        first(act(&UPDATE, &call, body)),
        Some((
            Code::Refused,
            "f-0001 is a finding, whose body stays: add a new finding with --supersedes f-0001".to_owned()
        ))
    );
    let criterion = |version: i64| {
        of("hy-0001")
            .with("criterion", "a sample of 20 parses")
            .with("version", version)
    };
    act(&UPDATE, &call, criterion(1))?;
    assert_eq!(stored(&setting, "hy-0001")?.criterion, "a sample of 20 parses");
    assert_eq!(
        first(act(&UPDATE, &call, criterion(2))).map(|(code, _)| code),
        Some(Code::Refused)
    );
    let moved = act(&UPDATE, &call, of("s-0001").with("area", "eval"));
    assert_eq!(first(moved).map(|(code, _)| code), Some(Code::Refused));
    let titled = act(&UPDATE, &call, of("hy-0001").with("title", "\n").with("version", 2_i64));
    assert_eq!(first(titled).map(|(code, _)| code), Some(Code::Refused));
    Ok(())
}

#[test]
fn an_update_without_a_change_or_of_a_missing_node_is_refused() -> Result<(), Box<dyn Error>> {
    let setting = project("nothing")?;
    seed(&setting, Node::new("t-0001", Kind::Task, "Parse tables"), "b")?;
    let call = named(&setting, "a", NOW);
    assert_eq!(
        first(act(&UPDATE, &call, of("t-0001").with("version", 1_i64))),
        Some((
            Code::Argument,
            "update t-0001 names nothing to change: pass a field such as --title, or --status, --link, --unlink or \
             --reviewed"
                .to_owned()
        ))
    );
    assert_eq!(
        first(act(&UPDATE, &call, of("t-zzzz").with("priority", 1_i64))),
        Some((Code::Missing, "no node t-zzzz: find its id with hypha find".to_owned()))
    );
    let wrong = act(&UPDATE, &call, of("t-0001").with("to", "two words"));
    assert_eq!(first(wrong).map(|(code, _)| code), Some(Code::Argument));
    Ok(())
}

#[test]
fn a_recipient_yet_to_call_is_taken_with_a_warning() -> Result<(), Box<dyn Error>> {
    let setting = project("awaited")?;
    let call = named(&setting, "a", NOW);
    let hint = added(&call, "hint", "Parse first", Arguments::default().with("to", "a"))?;
    let answer = act(&UPDATE, &call, of(&hint).with("to", "zed"))?;
    let warned = format!(
        "\n! zed has not called yet: it gets {hint} when it first calls, or hypha update {hint} --to <name> sends it \
         to one of a, all, human\n"
    );
    assert!(answer.contains(&warned), "{answer}");
    assert_eq!(stored(&setting, &hint)?.recipient, "zed");
    let known = act(&UPDATE, &call, of(&hint).with("to", "human"))?;
    assert!(!known.contains("has not called yet"), "{known}");
    Ok(())
}

#[test]
fn only_the_recipient_acknowledges_a_hint_and_nobody_one_to_all() -> Result<(), Box<dyn Error>> {
    let setting = project("acknowledging")?;
    let human = Call::new(setting.clone(), NOW, 5, Arguments::default());
    let to_a = added(&human, "hint", "Parse first", Arguments::default().with("to", "a"))?;
    let to_all = added(&human, "hint", "Commit often", Arguments::default())?;
    let (call, other) = (named(&setting, "a", NOW), named(&setting, "b", NOW));
    let acknowledge = |id: &str| of(id).with("status", "acknowledged");
    assert_eq!(
        first(act(&UPDATE, &other, acknowledge(&to_a))),
        Some((
            Code::Refused,
            format!("{to_a} goes to a, and only a acknowledges it: to end it, hypha update {to_a} --status expired")
        ))
    );
    assert_eq!(
        first(act(&UPDATE, &other, acknowledge(&to_all))).map(|(code, _)| code),
        Some(Code::Refused)
    );
    assert_eq!(stored(&setting, &to_a)?.status, Status::Active);
    act(&UPDATE, &call, acknowledge(&to_a))?;
    assert_eq!(stored(&setting, &to_a)?.status, Status::Acknowledged);
    act(&UPDATE, &other, of(&to_all).with("status", "expired"))?;
    assert_eq!(stored(&setting, &to_all)?.status, Status::Expired);
    Ok(())
}

#[test]
fn links_and_unlinks_carry_their_effects_on_questions() -> Result<(), Box<dyn Error>> {
    let setting = project("relinking")?;
    seed(&setting, Node::new("q-0001", Kind::Question, "Which parser?"), "b")?;
    let call = named(&setting, "a", NOW);
    let refs = Arguments::default().with("refs", list(&["src/a.rs#L1"]));
    let camelot = added(&call, "finding", "Camelot parses best", refs.clone())?;
    let tabula = added(&call, "finding", "Tabula parses well", refs)?;
    let answers = |id: &str, verb: &str| of(id).with(verb, list(&["answers:q-0001"]));
    let answer = act(&UPDATE, &call, answers(&camelot, "link"))?;
    assert!(answer.contains("\nlinked     answers q-0001\neffects    q-0001 answered\n"));
    let second = act(&UPDATE, &call, answers(&tabula, "link"))?;
    assert!(second.contains("\neffects    q-0001 stays answered\n"));
    assert_eq!(
        first(act(&UPDATE, &call, answers(&camelot, "link"))),
        Some((
            Code::Exists,
            format!("{camelot} answers q-0001 already: nothing to link")
        ))
    );
    let kept = act(&UPDATE, &call, answers(&camelot, "unlink"))?;
    assert!(kept.contains("\nunlinked answers q-0001\n"));
    assert!(!kept.contains("effects"));
    let reopened = act(&UPDATE, &call, answers(&tabula, "unlink"))?;
    assert!(reopened.contains("\neffects    q-0001 open again: no answer left\n"));
    assert_eq!(stored(&setting, "q-0001")?.status, Status::Open);
    assert_eq!(
        first(act(&UPDATE, &call, answers(&tabula, "unlink"))),
        Some((
            Code::Missing,
            format!("{tabula} has no link answers q-0001: hypha show {tabula} lists its links")
        ))
    );
    let malformed = act(&UPDATE, &call, of(&tabula).with("unlink", list(&["q-0001"])));
    assert_eq!(first(malformed).map(|(code, _)| code), Some(Code::Argument));
    Ok(())
}

#[test]
fn a_supersedes_link_cannot_be_unlinked_and_a_derived_from_one_can() -> Result<(), Box<dyn Error>> {
    let setting = project("unlinking")?;
    seed(&setting, Node::new("f-0001", Kind::Finding, "Spans need lines"), "b")?;
    let old = Node {
        status: Status::Superseded,
        ..Node::new("f-0002", Kind::Finding, "Spans need ruling lines")
    };
    seed(&setting, old, "b")?;
    let site = find(&setting.directory)?;
    write(&site, |ledger| {
        ledger.insert_link(&Link::new("f-0001", Relation::Supersedes, "f-0002"))?;
        ledger.insert_link(&Link::new("f-0001", Relation::DerivedFrom, "f-0002"))
    })?;
    let call = named(&setting, "a", NOW);
    let kept = act(
        &UPDATE,
        &call,
        of("f-0001").with("unlink", list(&["supersedes:f-0002"])),
    );
    assert_eq!(
        first(kept),
        Some((
            Code::Refused,
            "f-0001 supersedes f-0002 stays: supersede again with a new node instead".to_owned()
        ))
    );
    act(
        &UPDATE,
        &call,
        of("f-0001").with("unlink", list(&["derived_from:f-0002"])),
    )?;
    let links = read(&site, |ledger| ledger.links("f-0001"))?;
    assert_eq!(links.len(), 1);
    Ok(())
}

#[test]
fn the_review_mark_is_cleared_once_checked_and_refused_when_absent() -> Result<(), Box<dyn Error>> {
    let setting = project("reviewed")?;
    let flagged = Node {
        review: true,
        ..Node::new("t-0001", Kind::Task, "Parse tables")
    };
    seed(&setting, flagged, "b")?;
    let call = named(&setting, "a", NOW);
    let answer = act(&UPDATE, &call, of("t-0001").with("reviewed", true))?;
    assert!(answer.starts_with("updated t-0001 task open v2 p2 \"Parse tables\"\nreview mark cleared\n"));
    assert!(!stored(&setting, "t-0001")?.review);
    assert_eq!(
        first(act(&UPDATE, &call, of("t-0001").with("reviewed", true))),
        Some((
            Code::Refused,
            "t-0001 is not marked for review: nothing to clear".to_owned()
        ))
    );
    Ok(())
}
