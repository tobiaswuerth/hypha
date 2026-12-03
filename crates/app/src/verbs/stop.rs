use hypha_domain::answers::{Code, Failure};
use hypha_domain::render::runs::{absent, asked};
use hypha_store::Ledger;

use crate::table::{Context, Opening, Parameter, Tail, Verb};

const NAME: Parameter = Parameter::text("name", "the agent whose run to end, as hypha run named it")
    .positional()
    .required();

pub const STOP: Verb = Verb {
    name: "stop",
    summary: "End the command that hypha run started for an agent",
    agents: false,
    tail: Tail::Without,
    opening: Opening::Find,
    parameters: &[NAME],
    run,
    salvage: None,
};

pub fn run(ledger: &mut Ledger<'_>, context: &Context<'_>) -> Result<String, Failure> {
    let name = context.call.arguments.text(NAME.name).unwrap_or_default();
    if ledger.stop_run(name, context.call.now)? {
        return Ok(asked(name));
    }
    Err(Failure::new(Code::Missing, absent(name)))
}
