use std::path::Path;

use hypha_domain::answers::Failure;
use hypha_domain::render::orient::store;
use hypha_domain::setup::{AGENTS, Written, agents_file, report};
use hypha_store::{Ledger, put, text};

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
    let folder = &context.site.project;
    let agents = agents(&folder.join(AGENTS))?;
    let project = folder.display();
    let store = store(&observation(context.site));
    Ok(format!(
        "created the project in {project}\n{store}{}\n{SETUP}",
        report(agents)
    ))
}

fn agents(path: &Path) -> Result<Written, Failure> {
    let existing = text(path)?;
    let Some(file) = agents_file(existing.as_deref(), INSTRUCTIONS) else {
        return Ok(Written::Kept);
    };
    put(path, &file)?;
    Ok(if existing.is_some() {
        Written::Appended
    } else {
        Written::Created
    })
}
