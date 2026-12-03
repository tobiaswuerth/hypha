mod acts;
mod common;

use std::error::Error;

use acts::{act, added, stored};
use common::{NOW, claim, named, project, seed};
use hypha_app::{Arguments, CHECKPOINT, Call, GUARD, Setting};
use hypha_domain::answers::{Code, Failure};
use hypha_domain::guard::QUIET_SECONDS;
use hypha_domain::kinds::Kind;
use hypha_domain::ranking::GRACE_SECONDS;
use hypha_domain::values::Node;

fn editing() -> Arguments {
    Arguments::default()
}

fn stopping() -> Arguments {
    Arguments::default().with("stop", true)
}

fn refused(reason: &str) -> Result<String, Failure> {
    Err(Failure::new(Code::Refused, reason))
}

fn saved(call: &Call) -> Result<(), Box<dyn Error>> {
    act(&CHECKPOINT, call, Arguments::default().with("done", "tables parse"))?;
    Ok(())
}

fn claimed(name: &str, until: i64) -> Result<(Setting, String), Box<dyn Error>> {
    let setting = project(name)?;
    let human = Call::new(setting.clone(), NOW, 5, Arguments::default());
    let criterion = Arguments::default().with("criterion", "tables parse");
    let task = added(&human, "task", "Parse tables", criterion)?;
    claim(&setting, &task, "a", 0, until)?;
    Ok((setting, task))
}

#[test]
fn an_unnamed_caller_passes_the_guard_at_every_point() -> Result<(), Box<dyn Error>> {
    let setting = project("guard-unnamed")?;
    let call = Call::new(setting, NOW, 3, Arguments::default());
    assert_eq!(act(&GUARD, &call, editing())?, "");
    assert_eq!(act(&GUARD, &call, stopping())?, "");
    Ok(())
}

#[test]
fn a_named_agent_without_a_claim_of_its_own_is_refused_an_edit_with_the_call_that_takes_one()
-> Result<(), Box<dyn Error>> {
    let setting = project("guard-unclaimed")?;
    seed(&setting, Node::new("t-0001", Kind::Task, "Parse tables"), "human")?;
    claim(&setting, "t-0001", "b", 0, NOW + 3_600)?;
    let call = named(&setting, "a", NOW);
    assert_eq!(
        act(&GUARD, &call, editing()),
        refused("a holds no claimed task: take one with hypha next --claim before you edit")
    );
    assert_eq!(act(&GUARD, &call, stopping())?, "");
    Ok(())
}

#[test]
fn a_named_agent_edits_while_its_claim_lives_and_again_once_a_checkpoint_renews_it() -> Result<(), Box<dyn Error>> {
    let (setting, task) = claimed("guard-edit", NOW + 600)?;
    assert_eq!(act(&GUARD, &named(&setting, "a", NOW), editing())?, "");
    let later = named(&setting, "a", NOW + 600 + GRACE_SECONDS + 1_500);
    assert_eq!(
        act(&GUARD, &later, editing()),
        refused(&format!(
            "the lease of a's claim on {task} ran out 30 min ago: hypha checkpoint --task {task} --done \"<what is \
             done>\" renews it, then edit"
        ))
    );
    let lease = stored(&setting, &task)?.claim.map(|claim| claim.lease_until);
    assert_eq!(lease, Some(NOW + 600));
    saved(&later)?;
    assert_eq!(act(&GUARD, &later, editing())?, "");
    Ok(())
}

#[test]
fn a_named_agent_stops_once_its_claim_has_a_recent_checkpoint() -> Result<(), Box<dyn Error>> {
    let (setting, task) = claimed("guard-stop", NOW + 3_600)?;
    assert_eq!(act(&GUARD, &named(&setting, "a", NOW + 300), stopping())?, "");
    let quiet = named(&setting, "a", NOW + 900);
    assert_eq!(
        act(&GUARD, &quiet, stopping()),
        refused(&format!(
            "a holds {task} \"Parse tables\" with no checkpoint for 15 min: save where it stands with hypha \
             checkpoint --task {task} --done \"<what is done>\" --remaining \"<what remains>\", or finish it with \
             hypha conclude --task {task} --finding \"<what you found>\", before you stop"
        ))
    );
    saved(&quiet)?;
    assert_eq!(act(&GUARD, &quiet, stopping())?, "");
    let again = named(&setting, "a", NOW + 900 + QUIET_SECONDS);
    let asked = act(&GUARD, &again, stopping())
        .err()
        .ok_or("stopped after ten quiet minutes")?;
    assert_eq!(asked.code, Code::Refused);
    assert!(
        asked.message.contains("with no checkpoint for 10 min"),
        "{}",
        asked.message
    );
    Ok(())
}
