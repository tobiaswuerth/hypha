use hypha_domain::answers::Failure;
use hypha_domain::render::review::review;
use hypha_store::Ledger;

use crate::survey::concerns;
use crate::table::{Context, Opening, Tail, Verb};

pub const REVIEW: Verb = Verb {
    name: "review",
    summary: "What in the graph needs checking or fixing?",
    agents: true,
    tail: Tail::Appended,
    opening: Opening::Find,
    parameters: &[],
    run,
    salvage: None,
};

pub fn run(ledger: &mut Ledger<'_>, context: &Context<'_>) -> Result<String, Failure> {
    let call = context.call;
    Ok(review(&concerns(ledger, &call.actor, call.now)?))
}
