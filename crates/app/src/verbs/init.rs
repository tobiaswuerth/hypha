use hypha_domain::answers::Failure;
use hypha_domain::render::orient::store;
use hypha_store::Ledger;

use crate::observation;
use crate::table::{Context, Opening, Tail, Verb};
use crate::texts::{INSTRUCTIONS, SETUP};

pub const INIT: Verb = Verb {
    name: "init",
    summary: "Create the project's store in the current folder",
    agents: false,
    tail: Tail::Without,
    opening: Opening::Create,
    parameters: &[],
    run,
    salvage: None,
};

pub fn run(_ledger: &mut Ledger<'_>, context: &Context<'_>) -> Result<String, Failure> {
    let project = context.site.project.display();
    let store = store(&observation(context.site));
    Ok(format!(
        "created the project in {project}\n{store}\n{SETUP}\n  {INSTRUCTIONS}\n"
    ))
}
