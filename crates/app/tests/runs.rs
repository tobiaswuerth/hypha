mod common;

use std::error::Error;

use common::{NOW, claim, named, project, seed};
use hypha_app::{Arguments, Call, NEXT, POLICY, STOP, Setting, beat, begin, finish, perform, snapshot};
use hypha_domain::answers::{Code, Failure};
use hypha_domain::kinds::Kind;
use hypha_domain::planning::PLAN;
use hypha_domain::render::runs::RUN_SECONDS;
use hypha_domain::values::{Lease, Node};
use hypha_store::{find, read};

const PLAN_SECONDS: i64 = 600;

fn stop(setting: &Setting, name: &str, now: i64) -> Result<String, Failure> {
    let arguments = Arguments::default().with("name", name);
    perform(&STOP, &Call::new(setting.clone(), now, 3, arguments))
}

#[test]
fn a_run_holds_its_name_until_it_finishes() -> Result<(), Box<dyn Error>> {
    let setting = project("run-name")?;
    assert_eq!(
        begin(&setting, "a", "agent --model small", NOW)?,
        "running a: agent --model small (hypha stop a ends it)\n"
    );
    let busy = begin(&setting, "a", "agent", NOW + 5).err().ok_or("ran twice")?;
    assert_eq!(busy.code, Code::Exists);
    assert_eq!(
        busy.message,
        "a runs already: agent --model small, started just now: hypha stop a ends it, or pick another name"
    );
    assert!(!beat(&setting, "a", NOW + 10)?);
    finish(&setting, "a")?;
    let absent = stop(&setting, "a", NOW + 20).err().ok_or("stopped a run that ended")?;
    assert_eq!(absent.code, Code::Missing);
    assert_eq!(absent.message, "no run of a: hypha status lists the agents that run");
    assert!(begin(&setting, "a", "agent", NOW + 30)?.starts_with("running a: agent"));
    Ok(())
}

#[test]
fn stop_asks_a_live_run_to_end_and_its_next_beat_hears_it() -> Result<(), Box<dyn Error>> {
    let setting = project("run-stop")?;
    begin(&setting, "a", "agent", NOW)?;
    assert_eq!(
        stop(&setting, "a", NOW + 5)?,
        "asked a's run to stop: its command ends within seconds\n"
    );
    assert!(beat(&setting, "a", NOW + 6)?);
    Ok(())
}

#[test]
fn a_run_that_stopped_beating_gives_its_name_up_and_one_whose_record_is_gone_stops() -> Result<(), Box<dyn Error>> {
    let setting = project("run-stale")?;
    begin(&setting, "a", "agent", NOW)?;
    let stale = stop(&setting, "a", NOW + RUN_SECONDS)
        .err()
        .ok_or("stopped a stale run")?;
    assert_eq!(stale.code, Code::Missing);
    assert!(begin(&setting, "a", "helper", NOW + RUN_SECONDS)?.starts_with("running a: helper"));
    finish(&setting, "a")?;
    assert!(beat(&setting, "a", NOW + RUN_SECONDS + 1)?);
    Ok(())
}

#[test]
fn a_run_takes_a_name_an_agent_may_act_under() -> Result<(), Box<dyn Error>> {
    let setting = project("run-all")?;
    let refused = begin(&setting, "all", "agent", NOW).err().ok_or("ran as all")?;
    assert_eq!(refused.code, Code::Argument);
    Ok(())
}

#[test]
fn stopping_a_run_leaves_the_claims_of_its_agent_to_their_leases() -> Result<(), Box<dyn Error>> {
    let setting = project("run-claims")?;
    seed(&setting, Node::new("t-0001", Kind::Task, "Parse tables"), "human")?;
    claim(&setting, "t-0001", "a", 0, NOW + 900)?;
    begin(&setting, "a", "agent", NOW)?;
    let by_b = Call {
        arguments: Arguments::default().with("name", "a"),
        ..named(&setting, "b", NOW + 5)
    };
    assert!(perform(&STOP, &by_b)?.starts_with("asked a's run to stop"));
    assert!(beat(&setting, "a", NOW + 6)?);
    finish(&setting, "a")?;
    let site = find(&setting.directory)?;
    let task = read(&site, |ledger| ledger.node("t-0001"))?.ok_or("no task")?;
    assert_eq!(
        task.claim.map(|held| (held.owner, held.lease_until)),
        Some(("a".to_owned(), NOW + 6 + setting.lease))
    );
    Ok(())
}

#[test]
fn a_beat_renews_the_claims_of_its_run_by_the_lease_of_the_setting() -> Result<(), Box<dyn Error>> {
    let setting = project("run-renews")?;
    seed(&setting, Node::new("t-0001", Kind::Task, "Parse tables"), "human")?;
    claim(&setting, "t-0001", "a", 0, NOW + 900)?;
    begin(&setting, "a", "agent", NOW)?;
    assert!(!beat(&setting, "a", NOW + 10)?);
    let site = find(&setting.directory)?;
    let task = read(&site, |ledger| ledger.node("t-0001"))?.ok_or("no task")?;
    assert_eq!(task.claim.map(|held| held.lease_until), Some(NOW + 10 + setting.lease));
    Ok(())
}

fn planning(setting: &Setting, who: &str, now: i64) -> Result<Option<Lease>, Box<dyn Error>> {
    let call = Call {
        arguments: Arguments::default().with("claim", true),
        ..named(setting, who, now)
    };
    perform(&NEXT, &call)?;
    let site = find(&setting.directory)?;
    Ok(read(&site, |ledger| ledger.lease(PLAN))?)
}

#[test]
fn a_beat_extends_the_planning_lease_of_its_run_and_no_other() -> Result<(), Box<dyn Error>> {
    let setting = project("run-plans")?;
    seed(
        &setting,
        Node::new("g-0001", Kind::Goal, "Cut the import time"),
        "human",
    )?;
    let held = planning(&setting, "a", NOW)?.ok_or("no one plans")?;
    assert_eq!((held.owner.as_str(), held.until), ("a", NOW + PLAN_SECONDS));
    begin(&setting, "b", "agent", NOW)?;
    assert!(!beat(&setting, "b", NOW + 100)?);
    let site = find(&setting.directory)?;
    assert_eq!(read(&site, |ledger| ledger.lease(PLAN))?, Some(held.clone()));
    begin(&setting, "a", "agent", NOW)?;
    assert!(!beat(&setting, "a", NOW + 100)?);
    let extended = read(&site, |ledger| ledger.lease(PLAN))?.ok_or("the lease went")?;
    assert_eq!(
        (extended.owner, extended.until, extended.seq),
        ("a".to_owned(), NOW + 100 + PLAN_SECONDS, held.seq)
    );
    Ok(())
}

#[test]
fn a_beat_holds_the_planning_lease_for_the_seconds_the_policy_says() -> Result<(), Box<dyn Error>> {
    let setting = project("run-plans-policy")?;
    seed(
        &setting,
        Node::new("g-0001", Kind::Goal, "Cut the import time"),
        "human",
    )?;
    let by_hand = Arguments::default().with("set", vec!["plan_seconds=90".to_owned()]);
    perform(&POLICY, &Call::new(setting.clone(), NOW, 3, by_hand))?;
    let held = planning(&setting, "a", NOW)?.ok_or("no one plans")?;
    assert_eq!(held.until, NOW + 90);
    begin(&setting, "a", "agent", NOW)?;
    assert!(!beat(&setting, "a", NOW + 40)?);
    let site = find(&setting.directory)?;
    let extended = read(&site, |ledger| ledger.lease(PLAN))?.ok_or("the lease went")?;
    assert_eq!(extended.until, NOW + 40 + 90);
    Ok(())
}

#[test]
fn a_snapshot_lists_the_live_runs_until_they_stop_beating() -> Result<(), Box<dyn Error>> {
    let setting = project("run-snapshot")?;
    begin(&setting, "a", "agent", NOW)?;
    let names: Vec<String> = snapshot(&setting.directory, NOW + 5)?
        .runs
        .into_iter()
        .map(|running| running.run.name)
        .collect();
    assert_eq!(names, ["a"]);
    assert_eq!(snapshot(&setting.directory, NOW + RUN_SECONDS)?.runs, []);
    Ok(())
}

#[test]
fn a_beat_of_a_project_whose_store_cannot_be_written_fails_as_storage() -> Result<(), Box<dyn Error>> {
    let setting = project("run-broken")?;
    begin(&setting, "a", "agent", NOW)?;
    let site = find(&setting.directory)?;
    std::fs::write(&site.store, b"not a database, and no more than a few bytes of it")?;
    let failure = beat(&setting, "a", NOW + 1).err().ok_or("beat a broken store")?;
    assert_eq!(failure.code, Code::Storage);
    Ok(())
}
