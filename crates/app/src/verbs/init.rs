use hypha_domain::answers::Failure;
use hypha_domain::render::orient::store;
use hypha_domain::setup::{AGENTS, CLAUDE, MCP, MCP_JSON, Written, agents_file, linked, report};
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
    let agents_path = folder.join(AGENTS);
    let existing = text(&agents_path)?;
    let agents = match agents_file(existing.as_deref(), INSTRUCTIONS) {
        Some(file) => {
            put(&agents_path, &file)?;
            if existing.is_some() {
                Written::Appended
            } else {
                Written::Created
            }
        }
        None => Written::Kept,
    };
    let mcp_path = folder.join(MCP);
    let mcp = if text(&mcp_path)?.is_some() {
        Written::Kept
    } else {
        put(&mcp_path, MCP_JSON)?;
        Written::Created
    };
    let claude = linked(text(&folder.join(CLAUDE))?.as_deref());
    let project = folder.display();
    let store = store(&observation(context.site));
    Ok(format!(
        "created the project in {project}\n{store}{}\n{SETUP}",
        report(agents, mcp, claude)
    ))
}
