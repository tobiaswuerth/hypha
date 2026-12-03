use hypha_domain::answers::Failure;
use hypha_domain::guard::{Held, edit, stop};
use hypha_domain::render::hooks::{blocked, denied};
use hypha_domain::work::last_checkpoint;
use hypha_store::Ledger;

use crate::table::{Context, Opening, Parameter, Tail, Verb};

const STOP: Parameter = Parameter::flag("stop", "judge the end of a turn instead of an edit");

pub const GUARD: Verb = Verb {
    name: "guard",
    summary: "Answer Claude Code's hooks: a named agent edits only under a live claim, and stops only after a checkpoint",
    agents: false,
    tail: Tail::Without,
    opening: Opening::Find,
    parameters: &[STOP],
    run,
    salvage: None,
};

pub fn run(ledger: &mut Ledger<'_>, context: &Context<'_>) -> Result<String, Failure> {
    let call = context.call;
    if !call.named {
        return Ok(String::new());
    }
    let mut held = Vec::new();
    for task in ledger.claims(&call.actor)? {
        let saved = last_checkpoint(&ledger.checkpoints(&task.id)?).map(|checkpoint| checkpoint.at);
        held.push(Held { task, saved });
    }
    let answer = if call.arguments.flag(STOP.name) {
        stop(&call.actor, &held, call.now).as_deref().map(blocked)
    } else {
        edit(&call.actor, &held, call.now).as_deref().map(denied)
    };
    Ok(answer.unwrap_or_default())
}
