use std::collections::BTreeSet;

use hypha_domain::answers::Failure;
use hypha_domain::render::show::{MOST_BRANCH, MOST_DEPTH, Origin, Shown, show};
use hypha_domain::values::Node;
use hypha_store::Ledger;

use crate::graph::{derived, known};
use crate::table::{Context, Opening, Parameter, Tail, Verb};

const PARAMETERS: [Parameter; 2] = [
    Parameter::text("id", "the node's id, like t-9k2q")
        .positional()
        .required(),
    Parameter::flag("provenance", "also trace what it derives from, down to the evidence"),
];

pub const SHOW: Verb = Verb {
    name: "show",
    summary: "What does this node hold, and how is it linked?",
    agents: true,
    tail: Tail::Appended,
    opening: Opening::Find,
    parameters: &PARAMETERS,
    run,
    salvage: None,
};

pub fn run(ledger: &mut Ledger<'_>, context: &Context<'_>) -> Result<String, Failure> {
    let call = context.call;
    let node = known(ledger, call.arguments.text("id").unwrap_or_default())?;
    let provenance = if call.arguments.flag("provenance") {
        Some(origin(ledger, node.clone(), 0, &mut BTreeSet::new())?)
    } else {
        None
    };
    displayed(ledger, node, provenance, call.now)
}

pub fn displayed(ledger: &Ledger<'_>, node: Node, provenance: Option<Origin>, now: i64) -> Result<String, Failure> {
    let shown = Shown {
        links: ledger.links(&node.id)?,
        history: ledger.history(&node.id)?,
        checkpoints: ledger.checkpoints(&node.id)?,
        provenance,
        now,
        node,
    };
    Ok(show(&shown))
}

fn origin(ledger: &Ledger<'_>, node: Node, depth: usize, seen: &mut BTreeSet<String>) -> Result<Origin, Failure> {
    let repeat = !seen.insert(node.id.clone());
    let sources = if repeat { Vec::new() } else { derived(ledger, &node.id)? };
    let deeper = depth >= MOST_DEPTH && !sources.is_empty();
    let room = if deeper { 0 } else { MOST_BRANCH };
    let hidden = if deeper { 0 } else { sources.len().saturating_sub(room) };
    let mut traced = Vec::new();
    for source in sources.into_iter().take(room) {
        traced.push(origin(ledger, source, depth + 1, seen)?);
    }
    Ok(Origin {
        node,
        sources: traced,
        hidden,
        deeper,
        repeat,
    })
}
