mod acts;
mod common;

use std::error::Error;

use acts::{act, added, stored};
use common::{NOW, claim, named, project, seed};
use hypha_app::{Arguments, Call, ORIENT, SHOW, Setting, UPDATE, perform};
use hypha_domain::answers::{Code, Failure};
use hypha_domain::kinds::Kind;
use hypha_domain::ranking::{GRACE_SECONDS, STALE_SECONDS};
use hypha_domain::relations::Relation;
use hypha_domain::statuses::Status;
use hypha_domain::values::{Change, Checkpoint, Link, Node, Operation};
use hypha_store::{find, read, write};

fn to(id: &str, status: &str) -> Arguments {
    Arguments::default().with("id", id).with("status", status)
}

fn first<T>(outcome: Result<T, Failure>) -> Option<(Code, String)> {
    outcome.err().map(|failure| {
        (
            failure.code,
            failure.message.lines().next().unwrap_or_default().to_owned(),
        )
    })
}

fn history(setting: &Setting, id: &str) -> Result<Vec<Change>, Box<dyn Error>> {
    let site = find(&setting.directory)?;
    Ok(read(&site, |ledger| ledger.history(id))?)
}

fn logged(changes: &[Change]) -> Vec<(Operation, String, String)> {
    changes
        .iter()
        .skip(1)
        .map(|change| (change.operation, change.actor.clone(), change.detail.clone()))
        .collect()
}

#[test]
fn a_manual_move_is_logged_with_its_reason_and_the_rest_name_their_verb() -> Result<(), Box<dyn Error>> {
    let setting = project("manual")?;
    seed(&setting, Node::new("g-0001", Kind::Goal, "Tables load"), "b")?;
    seed(&setting, Node::new("t-0001", Kind::Task, "Parse tables"), "b")?;
    let call = named(&setting, "a", NOW);
    let answer = act(&UPDATE, &call, to("g-0001", "met").with("reason", "all load"))?;
    assert!(answer.starts_with("updated g-0001 goal met v2 p2 \"Tables load\"\nmoved open -> met\n"));
    assert_eq!(
        logged(&history(&setting, "g-0001")?),
        [(Operation::Status, "a".to_owned(), "open -> met: all load".to_owned())]
    );
    assert_eq!(
        first(act(&UPDATE, &call, to("t-0001", "done"))),
        Some((
            Code::Refused,
            "t-0001 is done only by conclude: claim it with hypha next --task t-0001, then run hypha conclude"
                .to_owned()
        ))
    );
    assert_eq!(
        first(act(&UPDATE, &call, to("g-0001", "bogus"))),
        Some((
            Code::Argument,
            "a goal has no status bogus: use one of open, met, dropped, later".to_owned()
        ))
    );
    let reasoned = act(
        &UPDATE,
        &call,
        Arguments::default().with("id", "g-0001").with("reason", "why"),
    );
    assert_eq!(first(reasoned).map(|(code, _)| code), Some(Code::Argument));
    Ok(())
}

#[test]
fn another_agent_verifies_a_finding_and_its_author_only_with_a_named_test() -> Result<(), Box<dyn Error>> {
    let setting = project("verifying")?;
    let call = named(&setting, "a", NOW);
    let refs = Arguments::default().with("refs", vec!["src/a.rs#L1".to_owned()]);
    let spans = added(&call, "finding", "Spans need ruling lines", refs.clone())?;
    let fonts = added(&call, "finding", "Fonts break the parser", refs)?;
    assert_eq!(
        first(act(&UPDATE, &call, to(&spans, "verified"))),
        Some((
            Code::Refused,
            format!(
                "{spans} is your own finding: another agent verifies it, or name the test that checks it with \
                 --test <name>"
            )
        ))
    );
    act(&UPDATE, &named(&setting, "b", NOW), to(&spans, "verified"))?;
    assert_eq!(
        logged(&history(&setting, &spans)?),
        [(Operation::Verify, "b".to_owned(), String::new())]
    );
    let tested = act(&UPDATE, &call, to(&fonts, "verified").with("test", "parse_fonts"))?;
    assert!(tested.contains("\nchanged refs\nmoved stated -> verified\n"));
    assert_eq!(stored(&setting, &fonts)?.refs, ["src/a.rs#L1", "test:parse_fonts"]);
    let shown = act(&SHOW, &call, Arguments::default().with("id", fonts.as_str()))?;
    assert!(shown.contains("\nverified   by own test parse_fonts\n"));
    let stray = act(&UPDATE, &call, to(&fonts, "retracted").with("test", "parse_fonts"));
    assert_eq!(first(stray).map(|(code, _)| code), Some(Code::Argument));
    Ok(())
}

#[test]
fn retracting_needs_a_reason_and_marks_what_derives_from_it() -> Result<(), Box<dyn Error>> {
    let setting = project("retracting")?;
    seed(
        &setting,
        Node::new("f-0001", Kind::Finding, "Spans need ruling lines"),
        "a",
    )?;
    seed(&setting, Node::new("t-0001", Kind::Task, "Parse spans"), "b")?;
    let site = find(&setting.directory)?;
    write(&site, |ledger| {
        ledger.insert_link(&Link::new("t-0001", Relation::DerivedFrom, "f-0001"))
    })?;
    let call = named(&setting, "a", NOW);
    assert_eq!(
        first(act(&UPDATE, &call, to("f-0001", "retracted"))),
        Some((
            Code::Argument,
            "retracting f-0001 needs --reason: say why it no longer holds".to_owned()
        ))
    );
    let answer = act(&UPDATE, &call, to("f-0001", "retracted").with("reason", "wrong sample"))?;
    assert!(answer.contains("\neffects    marked for review: t-0001 (f-0001 was retracted: wrong sample)\n"));
    assert!(stored(&setting, "t-0001")?.review);
    let shown = act(&SHOW, &call, Arguments::default().with("id", "f-0001"))?;
    assert!(shown.contains("\nretracted  by a just now: wrong sample\n"));
    assert_eq!(
        logged(&history(&setting, "f-0001")?),
        [(
            Operation::Retract,
            "a".to_owned(),
            "stated -> retracted: wrong sample".to_owned()
        )]
    );
    Ok(())
}

#[test]
fn the_owner_frees_its_claim_and_another_agent_is_refused_while_it_is_live() -> Result<(), Box<dyn Error>> {
    let setting = project("freeing")?;
    seed(&setting, Node::new("t-0001", Kind::Task, "Parse tables"), "a")?;
    claim(&setting, "t-0001", "b", 0, NOW + 600)?;
    let refused = first(act(&UPDATE, &named(&setting, "c", NOW + 60), to("t-0001", "open")));
    assert_eq!(
        refused.map(|(code, text)| (code, text.split(": only").next().map(str::to_owned))),
        Some((
            Code::Refused,
            Some("t-0001 is held by b, claimed 1 min ago, no checkpoint yet".to_owned())
        ))
    );
    let answer = act(&UPDATE, &named(&setting, "b", NOW + 60), to("t-0001", "open"))?;
    assert!(answer.starts_with("updated t-0001 task open v3 p2 \"Parse tables\"\nmoved claimed -> open\n"));
    let freed = stored(&setting, "t-0001")?;
    assert_eq!((freed.status, freed.claim, freed.fence), (Status::Open, None, 1));
    assert_eq!(
        logged(&history(&setting, "t-0001")?),
        [(Operation::Status, "b".to_owned(), "claimed -> open".to_owned())]
    );
    Ok(())
}

#[test]
fn the_human_frees_a_live_claim_and_its_owner_hears_it() -> Result<(), Box<dyn Error>> {
    let setting = project("human")?;
    seed(&setting, Node::new("t-0001", Kind::Task, "Parse tables"), "a")?;
    claim(&setting, "t-0001", "b", 0, NOW + 600)?;
    perform(&ORIENT, &named(&setting, "b", NOW))?;
    let human = Call::new(setting.clone(), NOW + 60, 3, Arguments::default());
    let answer = act(&UPDATE, &human, to("t-0001", "dropped").with("reason", "moot"))?;
    assert!(answer.contains("\neffects    freed t-0001 from b\n"));
    assert_eq!(
        logged(&history(&setting, "t-0001")?),
        [
            (Operation::Release, "human".to_owned(), "freed from b".to_owned()),
            (
                Operation::Status,
                "human".to_owned(),
                "claimed -> dropped: moot".to_owned()
            ),
        ]
    );
    let told = perform(&ORIENT, &named(&setting, "b", NOW + 120))?;
    assert!(told.contains("! t-0001 was freed by human"));
    Ok(())
}

#[test]
fn a_stale_or_lapsed_claim_is_freed_by_anyone() -> Result<(), Box<dyn Error>> {
    let setting = project("stale")?;
    seed(&setting, Node::new("t-0001", Kind::Task, "Parse tables"), "a")?;
    seed(&setting, Node::new("t-0002", Kind::Task, "Parse cells"), "a")?;
    claim(&setting, "t-0001", "b", 0, NOW + 10 * STALE_SECONDS)?;
    claim(&setting, "t-0002", "b", 0, NOW + 100)?;
    let checkpoint = Checkpoint {
        task: "t-0001".to_owned(),
        seq: 4,
        at: NOW + 60,
        agent: "b".to_owned(),
        done: "parsed the header".to_owned(),
        remaining: String::new(),
        decisions: String::new(),
        uncertain: String::new(),
        late: false,
    };
    let late = Checkpoint {
        seq: 5,
        at: NOW + STALE_SECONDS,
        agent: "a".to_owned(),
        late: true,
        ..checkpoint.clone()
    };
    let site = find(&setting.directory)?;
    write(&site, |ledger| {
        ledger.insert_checkpoint(&checkpoint)?;
        ledger.insert_checkpoint(&late)
    })?;
    let early = named(&setting, "c", NOW + 60 + STALE_SECONDS - 1);
    assert_eq!(
        first(act(&UPDATE, &early, to("t-0001", "open"))).map(|(code, _)| code),
        Some(Code::Refused)
    );
    let quiet = named(&setting, "c", NOW + 60 + STALE_SECONDS);
    act(&UPDATE, &quiet, to("t-0001", "open"))?;
    let lapsed = named(&setting, "c", NOW + 100 + GRACE_SECONDS);
    act(&UPDATE, &lapsed, to("t-0002", "dropped"))?;
    let statuses = ["t-0001", "t-0002"].map(|id| stored(&setting, id).map(|task| task.status).ok());
    assert_eq!(statuses, [Some(Status::Open), Some(Status::Dropped)]);
    Ok(())
}
