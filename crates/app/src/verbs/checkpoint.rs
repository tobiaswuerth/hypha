use hypha_domain::answers::{Code, Failure};
use hypha_domain::render::work::saved;
use hypha_domain::work::unnamed;
use hypha_store::Ledger;

use crate::graph::known;
use crate::table::{Context, Opening, Parameter, Tail, Verb};
use crate::work::{DECISIONS, DONE, FENCE, REMAINING, TASK, UNCERTAIN, held, note, salvage, task_of};

const PARAMETERS: [Parameter; 6] = [TASK, DONE, REMAINING, DECISIONS, UNCERTAIN, FENCE];

pub const CHECKPOINT: Verb = Verb {
    name: "checkpoint",
    summary: "Save where my claimed task stands, so that anyone can go on from here",
    agents: true,
    tail: Tail::Appended,
    opening: Opening::Find,
    parameters: &PARAMETERS,
    run,
    salvage: Some(salvage),
};

pub fn run(ledger: &mut Ledger<'_>, context: &Context<'_>) -> Result<String, Failure> {
    let call = context.call;
    unnamed(call.named, call.session)?;
    let task = task_of(ledger, call)?;
    held(ledger, call, &task)?;
    let Some(count) = note(ledger, call, &task.id, false)? else {
        return Err(Failure::new(
            Code::Argument,
            "a checkpoint needs at least one of --done, --remaining, --decisions or --uncertain",
        ));
    };
    ledger.renew_task(&task.id, &call.actor, call.now.saturating_add(call.setting.lease))?;
    let renewed = known(ledger, &task.id)?;
    Ok(saved(&renewed, count, call.now))
}
