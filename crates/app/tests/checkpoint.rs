mod acts;
mod common;

use std::error::Error;
use std::path::PathBuf;

use acts::{act, added, stored};
use common::{NOW, claim, named, project, seed};
use hypha_app::{Arguments, CHECKPOINT, CONCLUDE, Call, MCP_LEASE_SECONDS, NEXT, SHOW, Setting, perform};
use hypha_domain::answers::{Code, Failure};
use hypha_domain::kinds::Kind;
use hypha_domain::values::{Node, Operation};
use hypha_domain::work::UNNAMED_CLAIM;
use hypha_store::{find, read};

fn first<T>(outcome: Result<T, Failure>) -> Option<(Code, String)> {
    outcome.err().map(|failure| {
        (
            failure.code,
            failure.message.lines().next().unwrap_or_default().to_owned(),
        )
    })
}

fn done(text: &str) -> Arguments {
    Arguments::default().with("done", text)
}

fn task(id: &str) -> Node {
    Node::new(id, Kind::Task, "Parse tables")
}

#[test]
fn a_checkpoint_of_the_one_claim_is_saved_counted_and_renews_the_lease() -> Result<(), Box<dyn Error>> {
    let setting = project("saving")?;
    seed(&setting, task("t-0001"), "human")?;
    let call = named(&setting, "a", NOW);
    act(&NEXT, &call, Arguments::default().with("claim", true))?;
    let later = named(&setting, "a", NOW + 1_800);
    let fields = done("parsed the header")
        .with("remaining", "merge cells")
        .with("decisions", "camelot")
        .with("uncertain", " ");
    let answer = act(&CHECKPOINT, &later, fields)?;
    assert!(
        answer.starts_with("saved checkpoint 1 of t-0001 · lease 1 h left\n"),
        "{answer}"
    );
    let second = act(&CHECKPOINT, &named(&setting, "a", NOW + 1_900), done("split cells"))?;
    assert!(second.starts_with("saved checkpoint 2 of t-0001 · "));
    let site = find(&setting.directory)?;
    let checkpoints = read(&site, |ledger| ledger.checkpoints("t-0001"))?;
    let newest = checkpoints.first().ok_or("no checkpoint")?;
    assert_eq!(
        (newest.done.as_str(), newest.agent.as_str(), newest.late),
        ("split cells", "a", false)
    );
    let oldest = checkpoints.last().ok_or("no checkpoint")?;
    assert_eq!(
        (
            oldest.remaining.as_str(),
            oldest.decisions.as_str(),
            oldest.uncertain.as_str()
        ),
        ("merge cells", "camelot", "")
    );
    let history = read(&site, |ledger| ledger.history("t-0001"))?;
    let logged = history.last().map(|change| (change.operation, change.seq));
    assert_eq!(logged, Some((Operation::Checkpoint, newest.seq)));
    let lease = stored(&setting, "t-0001")?.claim.map(|claim| claim.lease_until);
    assert_eq!(lease, Some(NOW + 1_900 + setting.lease));
    let shown = act(&SHOW, &call, Arguments::default().with("id", "t-0001"))?;
    assert!(
        shown.contains("\ncheckpoint  just now by a\n            done       split cells\n"),
        "{shown}"
    );
    Ok(())
}

#[test]
fn a_checkpoint_needs_a_name_a_claim_and_a_field() -> Result<(), Box<dyn Error>> {
    let setting = project("needing")?;
    for id in ["t-0001", "t-0002"] {
        seed(&setting, task(id), "human")?;
    }
    let unnamed = Call::new(setting.clone(), NOW, 3, done("parsed"));
    assert_eq!(
        first(perform(&CHECKPOINT, &unnamed)),
        Some((Code::Refused, UNNAMED_CLAIM.to_owned()))
    );
    let call = named(&setting, "a", NOW);
    assert_eq!(
        first(act(&CHECKPOINT, &call, done("parsed"))),
        Some((
            Code::Refused,
            "you hold no claim: pass --task <id>, or claim a task with hypha next --claim".to_owned()
        ))
    );
    claim(&setting, "t-0001", "a", 0, NOW + 600)?;
    claim(&setting, "t-0002", "a", 0, NOW + 600)?;
    assert_eq!(
        first(act(&CHECKPOINT, &call, done("parsed"))).map(|(code, _)| code),
        Some(Code::Argument)
    );
    assert_eq!(
        first(act(&CHECKPOINT, &call, Arguments::default().with("task", "t-0001"))),
        Some((
            Code::Argument,
            "a checkpoint needs at least one of --done, --remaining, --decisions or --uncertain".to_owned()
        ))
    );
    assert_eq!(
        first(act(&CHECKPOINT, &call, done("parsed").with("task", "t-zzzz"))).map(|(code, _)| code),
        Some(Code::Missing)
    );
    let saved = act(&CHECKPOINT, &call, done("parsed").with("task", "t-0002"))?;
    assert!(saved.starts_with("saved checkpoint 1 of t-0002 · lease 1 h left\n"));
    Ok(())
}

#[test]
fn another_process_under_the_same_name_needs_the_fence() -> Result<(), Box<dyn Error>> {
    let setting = project("fencing")?;
    seed(&setting, task("t-0001"), "human")?;
    let mcp = Setting {
        role: None,
        lease: MCP_LEASE_SECONDS,
        run_end: None,
        home: PathBuf::new(),
        ..setting.clone()
    };
    let served = named(&mcp, "a", NOW).in_session(9, "unused");
    act(&NEXT, &served, Arguments::default().with("claim", true))?;
    let other = named(&mcp, "a", NOW + 60).in_session(5, "unused");
    assert_eq!(
        first(act(&CHECKPOINT, &other, done("parsed"))),
        Some((
            Code::Refused,
            "t-0001 is held by another process acting as a (fence 1): if that process is gone, take it over with \
             hypha next --task t-0001"
                .to_owned()
        ))
    );
    let stale = done("parsed").with("fence", 7_i64);
    assert_eq!(
        first(act(&CHECKPOINT, &other, stale)).map(|(code, _)| code),
        Some(Code::Conflict)
    );
    let fenced = act(&CHECKPOINT, &other, done("parsed").with("fence", 1_i64))?;
    assert!(
        fenced.starts_with("saved checkpoint 1 of t-0001 · lease 15 min left\n"),
        "{fenced}"
    );
    let lease = stored(&setting, "t-0001")?
        .claim
        .map(|claim| (claim.session, claim.lease_until));
    assert_eq!(lease, Some((9, NOW + 60 + MCP_LEASE_SECONDS)));
    let command_line = act(&CHECKPOINT, &named(&setting, "a", NOW + 90), done("merged"))?;
    assert!(command_line.starts_with("saved checkpoint 2 of t-0001"));
    Ok(())
}

#[test]
fn the_old_owner_after_a_takeover_is_refused_and_keeps_its_checkpoint_as_a_late_one() -> Result<(), Box<dyn Error>> {
    let setting = project("late")?;
    seed(&setting, task("t-0001"), "human")?;
    let call = named(&setting, "a", NOW);
    act(&NEXT, &call, Arguments::default().with("claim", true))?;
    act(
        &NEXT,
        &named(&setting, "human", NOW + 60),
        Arguments::default().with("task", "t-0001"),
    )?;
    let late = named(&setting, "a", NOW + 120);
    let refused = act(&CHECKPOINT, &late, done("parsed the header").with("task", "t-0001"));
    let message = refused.err().map_or_else(String::new, |failure| failure.message);
    assert!(message.starts_with(
        "t-0001 is no longer yours: human holds it with fence 2; your checkpoint is kept as a late one; keep your \
         findings with hypha add finding \"<title>\" --from t-0001\nSINCE YOUR LAST CALL"
    ));
    assert!(message.contains("! t-0001 was taken over by human"), "{message}");
    let site = find(&setting.directory)?;
    let checkpoints = read(&site, |ledger| ledger.checkpoints("t-0001"))?;
    let kept: Vec<(&str, &str, bool)> = checkpoints
        .iter()
        .map(|checkpoint| (checkpoint.agent.as_str(), checkpoint.done.as_str(), checkpoint.late))
        .collect();
    assert_eq!(kept, [("a", "parsed the header", true)]);
    let shown = act(&SHOW, &call, Arguments::default().with("id", "t-0001"))?;
    assert!(
        shown.contains("\nlate       just now by a\n           done       parsed the header\n"),
        "{shown}"
    );
    let silent = act(&CHECKPOINT, &late, Arguments::default().with("task", "t-0001"));
    assert!(silent.is_err());
    let stranger = act(
        &CHECKPOINT,
        &named(&setting, "c", NOW + 120),
        done("x").with("task", "t-0001"),
    );
    assert!(stranger.is_err());
    assert_eq!(read(&site, |ledger| ledger.checkpoints("t-0001"))?.len(), 1);
    let finding = added(
        &late,
        "finding",
        "Headers parse",
        Arguments::default().with("from", vec!["t-0001".to_owned()]),
    )?;
    assert!(finding.starts_with("f-"));
    Ok(())
}

fn kept(setting: &Setting, task: &str) -> Result<Vec<(String, bool)>, Box<dyn Error>> {
    let site = find(&setting.directory)?;
    let checkpoints = read(&site, |ledger| ledger.checkpoints(task))?;
    Ok(checkpoints
        .into_iter()
        .map(|checkpoint| (checkpoint.done, checkpoint.late))
        .collect())
}

#[test]
fn the_old_owner_without_a_task_is_told_which_task_it_lost_and_keeps_its_checkpoint() -> Result<(), Box<dyn Error>> {
    let setting = project("forfeited")?;
    seed(&setting, task("t-0001"), "human")?;
    act(
        &NEXT,
        &named(&setting, "a", NOW),
        Arguments::default().with("claim", true),
    )?;
    act(
        &NEXT,
        &named(&setting, "human", NOW + 60),
        Arguments::default().with("task", "t-0001"),
    )?;
    let lost = "t-0001 is no longer yours: human holds it with fence 2; your checkpoint is kept as a late one; keep \
                your findings with hypha add finding \"<title>\" --from t-0001"
        .to_owned();
    for (at, notes) in [(120, "parsed the header"), (180, "merged the cells")] {
        let late = named(&setting, "a", NOW + at);
        assert_eq!(
            first(act(&CHECKPOINT, &late, done(notes))),
            Some((Code::Refused, lost.clone()))
        );
    }
    let expected =
        [("merged the cells", true), ("parsed the header", true)].map(|(notes, late)| (notes.to_owned(), late));
    assert_eq!(kept(&setting, "t-0001")?, expected);
    let stranger = named(&setting, "c", NOW + 240);
    assert_eq!(
        first(act(&CHECKPOINT, &stranger, done("x"))),
        Some((
            Code::Refused,
            "you hold no claim: pass --task <id>, or claim a task with hypha next --claim".to_owned()
        ))
    );
    Ok(())
}

#[test]
fn a_task_its_owner_ended_keeps_no_late_checkpoint_and_a_retry_hears_it_is_done() -> Result<(), Box<dyn Error>> {
    let setting = project("ended")?;
    for id in ["t-0001", "t-0002"] {
        seed(&setting, task(id), "human")?;
    }
    let call = named(&setting, "a", NOW);
    act(&NEXT, &call, Arguments::default().with("task", "t-0001"))?;
    act(
        &CONCLUDE,
        &call,
        Arguments::default().with("nothing", "the samples were empty"),
    )?;
    let again = done("parsed").with("task", "t-0001");
    assert_eq!(
        first(act(&CHECKPOINT, &call, again)),
        Some((
            Code::Refused,
            "t-0001 is done already, concluded by you: nothing to do; hypha show t-0001 lists its findings".to_owned()
        ))
    );
    act(&NEXT, &call, Arguments::default().with("task", "t-0002"))?;
    act(&CHECKPOINT, &call, done("read the samples"))?;
    act(&CONCLUDE, &call, Arguments::default().with("release", true))?;
    assert_eq!(
        first(act(&CHECKPOINT, &call, done("merged").with("task", "t-0002"))),
        Some((
            Code::Refused,
            "t-0002 is not claimed by you: it is open; claim a ready task with hypha next --claim".to_owned()
        ))
    );
    assert_eq!(
        first(act(&CHECKPOINT, &call, done("merged"))),
        Some((
            Code::Refused,
            "you hold no claim: pass --task <id>, or claim a task with hypha next --claim".to_owned()
        ))
    );
    assert_eq!(kept(&setting, "t-0001")?, []);
    assert_eq!(kept(&setting, "t-0002")?, [("read the samples".to_owned(), false)]);
    Ok(())
}

#[test]
fn a_checkpoint_renews_only_its_own_task() -> Result<(), Box<dyn Error>> {
    let setting = project("renewing")?;
    for id in ["t-0001", "t-0002"] {
        seed(&setting, task(id), "human")?;
    }
    let served = NOW + MCP_LEASE_SECONDS;
    claim(&setting, "t-0001", "a", 5, served)?;
    claim(&setting, "t-0002", "a", 5, served)?;
    let command_line = named(&setting, "a", NOW + 60);
    let fenced = done("from the terminal").with("task", "t-0001").with("fence", 1_i64);
    let saved = act(&CHECKPOINT, &command_line, fenced)?;
    assert!(
        saved.starts_with("saved checkpoint 1 of t-0001 · lease 1 h left\n"),
        "{saved}"
    );
    let leases = [stored(&setting, "t-0001")?, stored(&setting, "t-0002")?]
        .map(|task| task.claim.map(|claim| claim.lease_until));
    assert_eq!(leases, [Some(NOW + 60 + setting.lease), Some(served)]);
    Ok(())
}
