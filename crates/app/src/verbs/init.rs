use hypha_domain::answers::Failure;
use hypha_domain::render::orient::store;
use hypha_store::Ledger;

use crate::observation;
use crate::playbooks::begun;
use crate::table::{Context, Opening, Tail, Verb};
use crate::texts::SETUP;

pub const INIT: Verb = Verb {
    name: "init",
    summary: "Create the project's store in the current folder, with the default playbook's setup when there is one",
    agents: false,
    tail: Tail::Without,
    opening: Opening::Create,
    parameters: &[],
    run,
    salvage: None,
};

pub fn run(ledger: &mut Ledger<'_>, context: &Context<'_>) -> Result<String, Failure> {
    let project = context.site.project.display();
    let store = store(&observation(context.site));
    let playbook = begun(context.site, ledger, &context.call.setting.home)?;
    Ok(format!("created the project in {project}\n{store}\n{playbook}{SETUP}"))
}
