use hypha_domain::answers::{Code, Failure};
use hypha_domain::guard::{Held, edit, stop};
use hypha_domain::work::last_checkpoint;
use hypha_store::Ledger;

use crate::table::{Context, Opening, Parameter, Tail, Verb};

const STOP: Parameter = Parameter::flag("stop", "judge the end of a turn instead of an edit");

pub const GUARD: Verb = Verb {
    name: "guard",
    summary: "May a named agent edit now, or with --stop end its turn? A refusal exits with 2",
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
    let refusal = if call.arguments.flag(STOP.name) {
        stop(&call.actor, &held, call.now)
    } else {
        edit(&call.actor, &held, call.now)
    };
    refusal.map_or_else(|| Ok(String::new()), |reason| Err(Failure::new(Code::Refused, reason)))
}
