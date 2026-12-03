use std::path::Path;

use hypha_domain::answers::Failure;
use hypha_domain::render::orient::store;
use hypha_domain::setup::{
    AGENTS, CLAUDE, CLAUDE_FOLDER, HOOKS_JSON, HOOKS_MARK, MCP, MCP_JSON, MCP_MARK, SETTINGS, Setup, Written, advice,
    agents_file, linked, report, written,
};
use hypha_store::{Ledger, put, text};

use crate::observation;
use crate::table::{Context, Opening, Tail, Verb};
use crate::texts::{INSTRUCTIONS, SETUP};

pub const INIT: Verb = Verb {
    name: "init",
    summary: "Create the project in the current folder and set it up for agents",
    agents: false,
    tail: Tail::Without,
    opening: Opening::Create,
    parameters: &[],
    run,
    salvage: None,
};

pub fn run(_ledger: &mut Ledger<'_>, context: &Context<'_>) -> Result<String, Failure> {
    let folder = &context.site.project;
    let setup = Setup {
        agents: agents(&folder.join(AGENTS))?,
        mcp: unless_there(&folder.join(MCP), MCP_JSON, MCP_MARK)?,
        hooks: unless_there(&folder.join(CLAUDE_FOLDER).join(SETTINGS), HOOKS_JSON, HOOKS_MARK)?,
        claude_reads_agents: linked(text(&folder.join(CLAUDE))?.as_deref()),
    };
    let project = folder.display();
    let store = store(&observation(context.site));
    Ok(format!(
        "created the project in {project}\n{store}{}\n{SETUP}{}",
        report(&setup),
        advice(&setup)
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

fn unless_there(path: &Path, content: &str, mark: &str) -> Result<Written, Failure> {
    let outcome = written(text(path)?.as_deref(), mark);
    if outcome == Written::Created {
        put(path, content)?;
    }
    Ok(outcome)
}
