use hypha_domain::answers::Failure;
use hypha_domain::fields::note as checked;
use hypha_domain::render::delta::LATE;
use hypha_domain::values::{Checkpoint, Node, Operation};
use hypha_domain::work::{NOTES, chosen, forfeited, hold, lost, noted};
use hypha_store::Ledger;

use crate::Call;
use crate::graph::{known, log};
use crate::table::{Context, Parameter};

pub const TASK: Parameter = Parameter::text(
    "task",
    "the task you claimed, like t-9k2q; your one claimed task unless given",
);
pub const DONE: Parameter = Parameter::text("done", "what is done so far");
pub const REMAINING: Parameter = Parameter::text("remaining", "what remains to be done");
pub const DECISIONS: Parameter = Parameter::text("decisions", "what you decided, and why");
pub const UNCERTAIN: Parameter = Parameter::text("uncertain", "what you are unsure of");
pub const FENCE: Parameter = Parameter::number(
    "fence",
    "the fence of your claim, as next or show gave it; only from another process acting as you",
);

pub fn task_of(ledger: &Ledger<'_>, call: &Call) -> Result<Node, Failure> {
    match meant(ledger, call)? {
        Some(id) => known(ledger, &id),
        None => Ok(chosen(&ledger.claims(&call.actor)?)?.clone()),
    }
}

fn meant(ledger: &Ledger<'_>, call: &Call) -> Result<Option<String>, Failure> {
    if let Some(id) = call.arguments.text(TASK.name) {
        return Ok(Some(id.to_owned()));
    }
    if !ledger.claims(&call.actor)?.is_empty() {
        return Ok(None);
    }
    Ok(forfeited(&call.actor, &ledger.changes(0)?).map(str::to_owned))
}

pub fn notes(call: &Call) -> [&str; 4] {
    NOTES.map(|name| call.arguments.text(name).unwrap_or_default().trim())
}

pub fn held(ledger: &Ledger<'_>, call: &Call, task: &Node) -> Result<(), Failure> {
    let history = ledger.history(&task.id)?;
    let fence = call.arguments.number(FENCE.name);
    hold(task, &call.actor, call.session, fence, &history, noted(&notes(call)))
}

pub fn note(ledger: &mut Ledger<'_>, call: &Call, task: &str, late: bool) -> Result<Option<usize>, Failure> {
    let [done, remaining, decisions, uncertain] = notes(call);
    if !noted(&[done, remaining, decisions, uncertain]) {
        return Ok(None);
    }
    let [done_name, remaining_name, decisions_name, uncertain_name] = NOTES;
    let (done, remaining) = (checked(done_name, done)?, checked(remaining_name, remaining)?);
    let (decisions, uncertain) = (checked(decisions_name, decisions)?, checked(uncertain_name, uncertain)?);
    let detail = if late { LATE.to_owned() } else { String::new() };
    let seq = log(ledger, call, task, Operation::Checkpoint, detail)?;
    let checkpoint = Checkpoint {
        task: task.to_owned(),
        seq,
        at: call.now,
        agent: call.actor.clone(),
        done,
        remaining,
        decisions,
        uncertain,
        late,
    };
    ledger.insert_checkpoint(&checkpoint)?;
    let kept = ledger.checkpoints(task)?;
    Ok(Some(kept.iter().filter(|checkpoint| !checkpoint.late).count()))
}

pub fn salvage(ledger: &mut Ledger<'_>, context: &Context<'_>) -> Result<(), Failure> {
    let call = context.call;
    let Some(id) = meant(ledger, call)? else {
        return Ok(());
    };
    let Some(task) = ledger.node(&id)? else {
        return Ok(());
    };
    if lost(&task, &call.actor, &ledger.history(&id)?) {
        note(ledger, call, &id, true)?;
    }
    Ok(())
}
