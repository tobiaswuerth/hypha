use std::collections::BTreeMap;

use crate::ago::{lease, since};
use crate::audit::OWN_TEST;
use crate::kinds::Kind;
use crate::relations::Relation;
use crate::render::line::{header, line, markers};
use crate::render::lists::{DOT, cut, more, section};
use crate::statuses::{Status, moved};
use crate::values::{Change, Checkpoint, Link, Node, Operation};
use crate::work::{NOTES, last_checkpoint};

const MOVES: [Operation; 4] = [
    Operation::Status,
    Operation::Retract,
    Operation::Conclude,
    Operation::Release,
];

pub const MOST_LINKS: usize = 8;
pub const MOST_DEPTH: usize = 6;
pub const MOST_BRANCH: usize = 4;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Origin {
    pub node: Node,
    pub sources: Vec<Origin>,
    pub hidden: usize,
    pub deeper: bool,
    pub repeat: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Shown {
    pub node: Node,
    pub links: Vec<(Link, Node)>,
    pub history: Vec<Change>,
    pub checkpoints: Vec<Checkpoint>,
    pub provenance: Option<Origin>,
    pub now: i64,
}

#[must_use]
pub fn show(shown: &Shown) -> String {
    let node = &shown.node;
    let claimed = node.claim.as_ref().map_or_else(String::new, |claim| {
        let left = lease(claim.lease_until, shown.now);
        format!("by {}{DOT}{left}{DOT}fence {}", claim.owner, node.fence)
    });
    let parts = [
        header(node) + "\n",
        labelled("area", &node.area),
        labelled("tags", &node.tags.join(", ")),
        labelled("to", &node.recipient),
        labelled(
            "by",
            &format!("{}{DOT}{}", node.author, since(node.created_at, shown.now)),
        ),
        labelled("claimed", &claimed),
        labelled(criterion(node.kind), &node.criterion),
        labelled("review", &review(shown)),
        labelled("verified", &verified(shown)),
        labelled(node.status.name(), &reason(shown)),
        labelled("refs", &refs(shown)),
        labelled("body", &node.body),
        links(shown, true),
        links(shown, false),
        checkpoints(shown),
        shown.provenance.as_ref().map_or_else(String::new, provenance),
    ];
    parts.concat()
}

#[must_use]
pub fn content(node: &Node) -> String {
    let parts = [
        header(node) + "\n",
        labelled(criterion(node.kind), &node.criterion),
        labelled("body", &node.body),
    ];
    parts.concat().trim_end().to_owned()
}

#[must_use]
pub fn unproven(id: &str) -> String {
    format!("no evidence yet: add it with hypha update {id} --refs <file#L10-20>")
}

#[must_use]
pub const fn criterion(kind: Kind) -> &'static str {
    match kind {
        Kind::Goal => "when",
        Kind::Task => "done when",
        Kind::Hypothesis => "test",
        _ => "criterion",
    }
}

fn labelled(label: &str, value: &str) -> String {
    if value.is_empty() {
        return String::new();
    }
    let lines: Vec<String> = value.lines().map(str::to_owned).collect();
    section(label, &lines)
}

fn last(shown: &Shown, operation: Operation) -> Option<&Change> {
    shown.history.iter().rev().find(|change| change.operation == operation)
}

fn review(shown: &Shown) -> String {
    let node = &shown.node;
    if !node.review {
        return String::new();
    }
    let fix = format!("check it, then hypha update {} --reviewed", node.id);
    match last(shown, Operation::Review) {
        Some(change) => format!("{}: {fix}", change.detail),
        None => fix,
    }
}

fn verified(shown: &Shown) -> String {
    let change = last(shown, Operation::Verify).filter(|_| shown.node.status == Status::Verified);
    match change {
        Some(change) if change.detail.is_empty() => format!("by {}", change.actor),
        Some(change) if change.detail.starts_with(OWN_TEST) => format!("by {}", change.detail),
        Some(change) => format!("by {}, {}", change.actor, change.detail),
        None => String::new(),
    }
}

fn reason(shown: &Shown) -> String {
    let node = &shown.node;
    let latest = shown
        .history
        .iter()
        .rev()
        .find(|change| MOVES.contains(&change.operation));
    let Some(change) = latest else {
        return String::new();
    };
    let arrived = |from: &Status| change.detail.strip_prefix(&format!("{}: ", moved(*from, node.status)));
    match node.kind.statuses().iter().find_map(arrived) {
        Some(reason) => format!("by {} {}: {reason}", change.actor, since(change.at, shown.now)),
        None => String::new(),
    }
}

fn refs(shown: &Shown) -> String {
    let node = &shown.node;
    let sources: Vec<Kind> = shown
        .links
        .iter()
        .filter(|(link, _)| link.source == node.id && link.relation == Relation::DerivedFrom)
        .map(|(_, source)| source.kind)
        .collect();
    if node.lacks_evidence(&sources) {
        return unproven(&node.id);
    }
    node.refs.join("\n")
}

fn links(shown: &Shown, outward: bool) -> String {
    let id = shown.node.id.as_str();
    let mut groups: BTreeMap<Relation, Vec<String>> = BTreeMap::new();
    for (link, other) in shown.links.iter().filter(|(link, _)| (link.source == id) == outward) {
        let relation = if link.label.is_empty() {
            link.relation.to_string()
        } else {
            format!("{} ({})", link.relation, link.label)
        };
        let text = format!("{relation} {}", line(other, &markers(other, shown.now)));
        groups.entry(link.relation).or_default().push(text);
    }
    let lines: Vec<String> = groups
        .into_iter()
        .flat_map(|(relation, lines)| {
            cut(
                &lines,
                MOST_LINKS,
                &format!("hypha find --linked {id} --relation {relation}"),
            )
        })
        .collect();
    let label = if outward { "links out" } else { "links in" };
    labelled(label, &lines.join("\n"))
}

fn checkpoints(shown: &Shown) -> String {
    let now = shown.now;
    let last = last_checkpoint(&shown.checkpoints).map_or_else(String::new, |checkpoint| noted(checkpoint, now));
    let late: Vec<String> = shown
        .checkpoints
        .iter()
        .filter(|checkpoint| checkpoint.late)
        .map(|checkpoint| noted(checkpoint, now))
        .collect();
    labelled("checkpoint", &last) + &labelled("late", &late.concat())
}

#[must_use]
pub fn notes(checkpoint: &Checkpoint) -> [(&'static str, &str); 4] {
    let [done, remaining, decisions, uncertain] = NOTES;
    [
        (done, checkpoint.done.as_str()),
        (remaining, checkpoint.remaining.as_str()),
        (decisions, checkpoint.decisions.as_str()),
        (uncertain, checkpoint.uncertain.as_str()),
    ]
}

fn noted(checkpoint: &Checkpoint, now: i64) -> String {
    let head = format!("{} by {}\n", since(checkpoint.at, now), checkpoint.agent);
    let notes: String = notes(checkpoint)
        .into_iter()
        .map(|(label, text)| labelled(label, text))
        .collect();
    head + &notes
}

fn provenance(origin: &Origin) -> String {
    if origin.sources.is_empty() {
        let none = format!("none: {} derives from no node", origin.node.id);
        return section("sources", &[none]);
    }
    let mut lines = Vec::new();
    traced(origin, 0, &mut lines);
    section("sources", &lines)
}

fn traced(origin: &Origin, depth: usize, lines: &mut Vec<String>) {
    let indent = "  ".repeat(depth);
    let id = origin.node.id.as_str();
    for source in &origin.sources {
        lines.push(format!("{indent}{}", sourced(source)));
        traced(source, depth + 1, lines);
    }
    if origin.hidden > 0 {
        let call = format!("hypha find --linked {id} --relation derived_from");
        lines.push(format!("{indent}{}", more(origin.hidden, &call)));
    }
    if origin.deeper {
        lines.push(format!("{indent}deeper: hypha show {id} --provenance"));
    }
}

fn sourced(origin: &Origin) -> String {
    let node = &origin.node;
    let mut text = line(node, &[]);
    if !node.refs.is_empty() {
        text = format!("{text}{DOT}refs {}", node.refs.join(", "));
    }
    if origin.repeat {
        text.push_str(" (see above)");
    }
    text
}
