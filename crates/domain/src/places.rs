use std::collections::BTreeSet;

use crate::answers::{Code, Failure};
use crate::kinds::Kind;
use crate::relations::Relation;
use crate::statuses::Status;
use crate::values::{HUMAN, Link, Node};

#[must_use]
pub const fn placeable(kind: Kind) -> bool {
    matches!(kind, Kind::Goal | Kind::Task)
}

#[must_use]
pub fn anchored(chain: &[Node]) -> bool {
    chain.iter().any(|node| node.author == HUMAN && placeable(node.kind))
}

fn free(actor: &str, kind: Kind, chain: &[Node]) -> bool {
    actor == HUMAN || !placeable(kind) || anchored(chain)
}

pub fn placed(actor: &str, kind: Kind, parent: Option<&str>, chain: &[Node]) -> Result<(), Failure> {
    if free(actor, kind, chain) {
        return Ok(());
    }
    let message = match parent {
        None => format!(
            "a {kind} an agent adds is part of a goal the human set: add --parent <goal>, or --parent <task> for a part \
             of a task; hypha find --kind goal lists the goals"
        ),
        Some(id) => format!(
            "{id} is part of no goal the human set, so a {kind} under it would be outside them all: name a goal the \
             human set, or a task under one, with --parent; hypha find --kind goal lists the goals"
        ),
    };
    Err(Failure::new(Code::Refused, message))
}

pub fn kept(actor: &str, node: &Node, chain: &[Node]) -> Result<(), Failure> {
    if free(actor, node.kind, chain) {
        return Ok(());
    }
    let message = format!(
        "{} would be part of no goal the human set: put it under another in the same call with --link \
         part_of:<goal>",
        node.id
    );
    Err(Failure::new(Code::Refused, message))
}

#[must_use]
pub fn loose(nodes: &[Node], links: &[Link]) -> Vec<Node> {
    let wholes: BTreeSet<&str> = nodes
        .iter()
        .filter(|node| placeable(node.kind))
        .map(|node| node.id.as_str())
        .collect();
    let parts: BTreeSet<&str> = links
        .iter()
        .filter(|link| link.relation == Relation::PartOf && wholes.contains(link.target.as_str()))
        .map(|link| link.source.as_str())
        .collect();
    nodes
        .iter()
        .filter(|node| {
            let ended = node.kind == Kind::Goal && matches!(node.status, Status::Met | Status::Dropped);
            node.author != HUMAN && placeable(node.kind) && !ended && !parts.contains(node.id.as_str())
        })
        .cloned()
        .collect()
}
