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
pub const fn ended(status: Status) -> bool {
    matches!(status, Status::Met | Status::Dropped)
}

#[must_use]
pub fn anchored(chain: &[Node]) -> bool {
    chain.iter().any(|node| node.author == HUMAN && placeable(node.kind))
}

#[must_use]
pub fn closed(chain: &[Node]) -> Option<&Node> {
    chain.iter().find(|node| node.kind == Kind::Goal && ended(node.status))
}

fn refused(message: String) -> Failure {
    Failure::new(Code::Refused, message)
}

pub fn reopened(actor: &str, goal: &Node) -> Result<(), Failure> {
    let theirs = goal.kind == Kind::Goal && goal.author == HUMAN;
    if actor == HUMAN || !theirs || !ended(goal.status) {
        return Ok(());
    }
    Err(refused(format!(
        "{} is a goal the human set and is {}: only the human reopens it",
        goal.id,
        goal.status.name()
    )))
}

fn human_goal(node: &Node) -> bool {
    node.kind == Kind::Goal && node.author == HUMAN
}

fn theirs(id: &str) -> Failure {
    refused(format!("{id} is a goal the human set: only the human places it"))
}

pub fn placed(actor: &str, kind: Kind, parent: Option<&str>) -> Result<(), Failure> {
    if actor == HUMAN || !placeable(kind) || parent.is_some() {
        return Ok(());
    }
    Err(refused(format!(
        "a {kind} an agent adds is part of a goal the human set: add --parent <goal>, or --parent <task> for a part of \
         a task; hypha find --kind goal lists the goals"
    )))
}

pub fn nested(actor: &str, part: &Node, whole: &Node, chain: &[Node]) -> Result<(), Failure> {
    if actor == HUMAN || !placeable(part.kind) {
        return Ok(());
    }
    if human_goal(part) {
        return Err(theirs(&part.id));
    }
    if !placeable(whole.kind) {
        return Err(refused(format!(
            "{} is a {}: a goal or task of an agent is part of a goal or task",
            whole.id, whole.kind
        )));
    }
    if !anchored(chain) {
        return Err(refused(format!(
            "{} is part of no goal the human set, so a {} under it would be outside them all: name a goal the human \
             set, or a task under one; hypha find --kind goal lists the goals",
            whole.id, part.kind
        )));
    }
    open(whole, chain)
}

fn open(whole: &Node, chain: &[Node]) -> Result<(), Failure> {
    let Some(goal) = closed(chain) else {
        return Ok(());
    };
    let place = if goal.id == whole.id {
        format!("{} is {}", goal.id, goal.status)
    } else {
        format!("{} is under {}, which is {}", whole.id, goal.id, goal.status)
    };
    Err(refused(format!(
        "{place}: an agent places goals and tasks only under open goals; hypha find --kind goal --status open lists them"
    )))
}

pub fn kept(actor: &str, node: &Node, watched: &[(Node, bool, bool)]) -> Result<(), Failure> {
    if actor == HUMAN {
        return Ok(());
    }
    if human_goal(node) {
        return Err(theirs(&node.id));
    }
    let stranded: Vec<&str> = watched
        .iter()
        .filter(|(_, before, after)| *before && !*after)
        .map(|(each, _, _)| each.id.as_str())
        .collect();
    if stranded.is_empty() {
        return Ok(());
    }
    Err(refused(format!(
        "{} would be part of no goal the human set: put it under another in the same call with --link part_of:<goal>",
        stranded.join(", ")
    )))
}

pub fn circular(parts: &[Link], new: &Link) -> Result<(), Failure> {
    let mut seen: BTreeSet<&str> = BTreeSet::new();
    let mut open = vec![new.target.as_str()];
    while let Some(at) = open.pop() {
        if at == new.source {
            return Err(refused(format!(
                "{} part_of {} would close a circle: {} is part of {} already",
                new.source, new.target, new.target, new.source
            )));
        }
        if seen.insert(at) {
            open.extend(
                parts
                    .iter()
                    .filter(|link| link.relation == Relation::PartOf && link.source == at)
                    .map(|link| link.target.as_str()),
            );
        }
    }
    Ok(())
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
            let over = node.kind == Kind::Goal && ended(node.status);
            node.author != HUMAN && placeable(node.kind) && !over && !parts.contains(node.id.as_str())
        })
        .cloned()
        .collect()
}
