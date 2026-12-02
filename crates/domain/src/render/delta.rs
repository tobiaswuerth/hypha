use std::collections::{BTreeMap, BTreeSet};

use crate::kinds::Kind;
use crate::render::line::line;
use crate::render::lists::{number, section, tally};
use crate::values::{Change, EVERYONE, Node, Operation};

pub const MOST_DELTA: usize = 8;
pub const SINCE: &str = "SINCE YOUR LAST CALL";
pub const NOTHING_NEW: &str = "nothing new";
pub const LATE: &str = "late";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct News {
    pub actor: String,
    pub first: bool,
    pub crowded: bool,
    pub seen: i64,
    pub hints: Vec<Node>,
    pub changes: Vec<Change>,
    pub nodes: Vec<Node>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Delta {
    pub lines: Vec<String>,
    pub shown: Vec<String>,
}

type Quiet<'a> = (&'a Change, Option<&'a Node>);

#[must_use]
pub fn took_over(owner: &str) -> String {
    format!("took over from {owner}")
}

#[must_use]
pub fn freed(owner: &str) -> String {
    format!("freed from {owner}")
}

#[must_use]
pub fn quoted(hint: &Node) -> String {
    if hint.body.is_empty() {
        format!("\"{}\"", hint.title)
    } else {
        format!("\"{}\" (more: hypha show {})", hint.title, hint.id)
    }
}

#[must_use]
pub fn delta(news: &News) -> Delta {
    let actor = news.actor.as_str();
    let mut lines: Vec<(Option<&str>, String)> = Vec::new();
    if news.first {
        let text = format!("first call of {actor}: what others change from now on shows here");
        lines.push((None, text));
    }
    if news.crowded {
        let text = format!("! another process also acts as {actor}: give each agent its own HYPHA_AGENT");
        lines.push((None, text));
    }
    for hint in &news.hints {
        let text = format!("! {} hint from {}: {}", hint.id, hint.author, quoted(hint));
        lines.push((Some(hint.id.as_str()), text));
    }
    let hinted: BTreeSet<&str> = news.hints.iter().map(|hint| hint.id.as_str()).collect();
    let nodes: BTreeMap<&str, &Node> = news.nodes.iter().map(|node| (node.id.as_str(), node)).collect();
    let mut quiet: Vec<Quiet<'_>> = Vec::new();
    for change in &news.changes {
        if change.actor == actor || hinted.contains(change.entity.as_str()) {
            continue;
        }
        let node = nodes.get(change.entity.as_str()).copied();
        match alarm(change, node, actor) {
            Some(text) => lines.push((None, text)),
            None => quiet.push((change, node)),
        }
    }
    if let Some(text) = summary(&quiet) {
        lines.push((None, text));
    }
    let room = MOST_DELTA.saturating_sub(lines.len());
    let notable = notable(&quiet);
    let hidden = lines.len().saturating_sub(MOST_DELTA) + notable.len().saturating_sub(room);
    lines.extend(notable.into_iter().take(room).map(|text| (None, text)));
    lines.truncate(MOST_DELTA);
    let shown = lines.iter().filter_map(|(hint, _)| hint.map(str::to_owned)).collect();
    let mut texts: Vec<String> = lines.into_iter().map(|(_, text)| text).collect();
    if hidden > 0 {
        texts.push(format!("... and {hidden} more: hypha find --since {}", news.seen));
    }
    Delta { lines: texts, shown }
}

#[must_use]
pub fn recent(lines: &[String]) -> String {
    if lines.is_empty() {
        return section(SINCE, &[NOTHING_NEW.to_owned()]);
    }
    section(SINCE, lines)
}

fn alarm(change: &Change, node: Option<&Node>, actor: &str) -> Option<String> {
    let (entity, by) = (&change.entity, &change.actor);
    match (change.operation, node) {
        (Operation::Claim, _) if change.detail == took_over(actor) => {
            Some(format!("! {entity} was taken over by {by}"))
        }
        (Operation::Release, _) if change.detail == freed(actor) => Some(format!("! {entity} was freed by {by}")),
        (Operation::Add | Operation::Hint, Some(node)) if node.kind == Kind::Question && node.recipient == actor => {
            Some(format!("! {entity} asked of you by {by}: \"{}\"", node.title))
        }
        (Operation::Add | Operation::Hint, Some(node)) if node.kind == Kind::Hint && node.recipient == EVERYONE => {
            Some(format!("! {entity} hint from {by} to all: {}", quoted(node)))
        }
        (Operation::Checkpoint, Some(node)) if change.detail == LATE && mine(node, actor) => {
            Some(format!("! {entity} late checkpoint by {by}: hypha show {entity}"))
        }
        (operation, Some(node)) if mine(node, actor) => {
            let detail = if change.detail.is_empty() {
                String::new()
            } else {
                format!(": {}", change.detail)
            };
            marked(operation).map(|word| format!("! {entity} {word} by {by}{detail}"))
        }
        _ => None,
    }
}

fn mine(node: &Node, actor: &str) -> bool {
    node.author == actor || node.claim.as_ref().is_some_and(|claim| claim.owner == actor)
}

const fn marked(operation: Operation) -> Option<&'static str> {
    match operation {
        Operation::Status => Some("moved"),
        Operation::Conclude => Some("concluded"),
        Operation::Review => Some("marked for review"),
        Operation::Verify => Some("verified"),
        Operation::Supersede => Some("superseded"),
        Operation::Retract => Some("retracted"),
        _ => None,
    }
}

fn summary(quiet: &[Quiet<'_>]) -> Option<String> {
    if quiet.is_empty() {
        return None;
    }
    let added: Vec<Kind> = quiet
        .iter()
        .filter(|(change, _)| change.operation == Operation::Add)
        .filter_map(|(_, node)| node.map(|node| node.kind))
        .collect();
    let rest = quiet.len().saturating_sub(added.len());
    let mut parts = Vec::new();
    if !added.is_empty() {
        parts.push(tally(&added));
    }
    if rest > 0 {
        parts.push(number(rest, "other change", "other changes"));
    }
    let actors: BTreeSet<&str> = quiet.iter().map(|(change, _)| change.actor.as_str()).collect();
    let actors: Vec<&str> = actors.into_iter().collect();
    Some(format!("+ {} by {}", parts.join(", "), actors.join(", ")))
}

fn notable(quiet: &[Quiet<'_>]) -> Vec<String> {
    quiet
        .iter()
        .rev()
        .filter(|(change, _)| change.operation == Operation::Add)
        .filter_map(|(_, node)| *node)
        .map(|node| format!("+ {}", line(node, &[])))
        .collect()
}
