use core::fmt::{self, Display, Formatter};
use std::collections::{BTreeMap, BTreeSet, VecDeque};

use crate::answers::{Code, Failure};
use crate::kinds::Kind;
use crate::statuses::Status;
use crate::values::{Link, Node};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Relation {
    Blocks,
    PartOf,
    DerivedFrom,
    Supports,
    Opposes,
    Supersedes,
    Answers,
    Tests,
    Relates,
}

pub const RELATIONS: [Relation; 9] = [
    Relation::Blocks,
    Relation::PartOf,
    Relation::DerivedFrom,
    Relation::Supports,
    Relation::Opposes,
    Relation::Supersedes,
    Relation::Answers,
    Relation::Tests,
    Relation::Relates,
];

pub const RELATION_NAMES: [&str; 9] = [
    "blocks",
    "part_of",
    "derived_from",
    "supports",
    "opposes",
    "supersedes",
    "answers",
    "tests",
    "relates",
];

pub const SUPERSEDING: [Kind; 3] = [Kind::Finding, Kind::Decision, Kind::Summary];

impl Relation {
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Blocks => "blocks",
            Self::PartOf => "part_of",
            Self::DerivedFrom => "derived_from",
            Self::Supports => "supports",
            Self::Opposes => "opposes",
            Self::Supersedes => "supersedes",
            Self::Answers => "answers",
            Self::Tests => "tests",
            Self::Relates => "relates",
        }
    }

    #[must_use]
    pub fn named(name: &str) -> Option<Self> {
        RELATIONS.into_iter().find(|relation| relation.name() == name)
    }
}

impl Display for Relation {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.name())
    }
}

pub fn relation_of(name: &str) -> Result<Relation, Failure> {
    Relation::named(name).ok_or_else(|| {
        Failure::new(
            Code::Argument,
            format!("{name} is no relation: use one of {}", RELATION_NAMES.join(", ")),
        )
    })
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Item {
    pub relation: Relation,
    pub id: String,
    pub label: String,
}

impl Item {
    #[must_use]
    pub fn new(relation: Relation, id: &str) -> Self {
        Self {
            relation,
            id: id.to_owned(),
            label: String::new(),
        }
    }
}

pub fn answering<'a>(items: impl IntoIterator<Item = &'a Item>) -> bool {
    items.into_iter().any(|item| item.relation == Relation::Answers)
}

pub fn item(text: &str) -> Result<Item, Failure> {
    let Some((name, rest)) = text.trim().split_once(':') else {
        return Err(unlike(text));
    };
    let relation = relation_of(name.trim())?;
    let (id, label) = rest.split_once(':').unwrap_or((rest, ""));
    let (id, label) = (id.trim(), label.trim());
    if id.is_empty() {
        return Err(unlike(text));
    }
    if !label.is_empty() && relation != Relation::Relates {
        let message = format!("only relates takes a label: write {relation}:{id}");
        return Err(Failure::new(Code::Argument, message));
    }
    Ok(Item {
        relation,
        id: id.to_owned(),
        label: label.to_owned(),
    })
}

fn unlike(text: &str) -> Failure {
    let message =
        format!("\"{text}\" is no link: write <relation>:<id>, like supersedes:f-31cq or relates:t-9k2q:<label>");
    Failure::new(Code::Argument, message)
}

pub fn admit(source: &Node, target: &Node, relation: Relation, successor: Option<&str>) -> Result<(), Failure> {
    let (from, to) = (source.id.as_str(), target.id.as_str());
    if from == to {
        return Err(itself(from, relation));
    }
    match relation {
        Relation::Blocks => blocking(source, target),
        Relation::Answers if target.kind != Kind::Question => Err(refused(format!(
            "{to} is a {}: answers links a node to a question",
            target.kind
        ))),
        Relation::Tests if source.kind != Kind::Task || target.kind != Kind::Hypothesis => Err(refused(format!(
            "{from} is a {} and {to} a {}: tests links a task to a hypothesis",
            source.kind, target.kind
        ))),
        Relation::Supersedes => superseding(source, target, successor),
        _ => Ok(()),
    }
}

fn blocking(source: &Node, target: &Node) -> Result<(), Failure> {
    let (from, to) = (source.id.as_str(), target.id.as_str());
    if !source.kind.blocker() {
        return Err(refused(format!(
            "{from} is a {} and cannot block: only a goal, task, question or hypothesis blocks",
            source.kind
        )));
    }
    if target.kind != Kind::Task {
        return Err(refused(format!("{to} is a {}: only a task is blocked", target.kind)));
    }
    if target.status != Status::Open {
        return Err(refused(format!(
            "{to} is {}: only an open task is blocked",
            target.status
        )));
    }
    Ok(())
}

fn superseding(source: &Node, target: &Node, successor: Option<&str>) -> Result<(), Failure> {
    let (from, to) = (source.id.as_str(), target.id.as_str());
    if source.kind != target.kind || !SUPERSEDING.contains(&target.kind) {
        return Err(refused(format!(
            "{from} is a {} and {to} a {}: supersedes links two findings, two decisions or two summaries",
            source.kind, target.kind
        )));
    }
    if !source.status.current() {
        return Err(refused(format!(
            "{from} is {}: only a current {} supersedes",
            source.status, source.kind
        )));
    }
    if let Some(successor) = successor.filter(|_| target.status == Status::Superseded) {
        return Err(refused(format!(
            "{to} is superseded by {successor} already: supersede {successor} instead"
        )));
    }
    if !target.status.current() {
        return Err(refused(format!(
            "{to} is {}: only a current {} is superseded",
            target.status, target.kind
        )));
    }
    Ok(())
}

pub fn acyclic(links: &[Link], source: &str, target: &str) -> Result<(), Failure> {
    if source == target {
        return Err(itself(source, Relation::Blocks));
    }
    let mut onward: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
    for link in links.iter().filter(|link| link.relation == Relation::Blocks) {
        onward
            .entry(link.source.as_str())
            .or_default()
            .push(link.target.as_str());
    }
    let mut reached: BTreeMap<&str, &str> = BTreeMap::new();
    let mut seen: BTreeSet<&str> = BTreeSet::from([target]);
    let mut waiting: VecDeque<&str> = VecDeque::from([target]);
    while let Some(node) = waiting.pop_front() {
        for &next in onward.get(node).into_iter().flatten() {
            if seen.insert(next) {
                reached.insert(next, node);
                waiting.push_back(next);
            }
        }
    }
    if !seen.contains(source) {
        return Ok(());
    }
    let mut path = vec![source];
    while let Some(&before) = path.last().and_then(|last| reached.get(last)) {
        path.push(before);
    }
    path.reverse();
    Err(refused(format!(
        "{source} blocks {target} would close a cycle, since {}: unlink one of these first",
        path.join(" blocks ")
    )))
}

pub fn detach(link: &Link) -> Result<(), Failure> {
    if link.relation == Relation::Supersedes {
        return Err(refused(format!(
            "{} supersedes {} stays: supersede again with a new node instead",
            link.source, link.target
        )));
    }
    Ok(())
}

fn itself(id: &str, relation: Relation) -> Failure {
    refused(format!(
        "{id} cannot link to itself with {relation}: name two different nodes"
    ))
}

fn refused(message: String) -> Failure {
    Failure::new(Code::Refused, message)
}
