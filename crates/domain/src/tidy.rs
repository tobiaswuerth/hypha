use std::collections::{BTreeMap, BTreeSet};

use crate::audit::contradictions;
use crate::kinds::Kind;
use crate::profiles::TIDY;
use crate::relations::Relation;
use crate::statuses::Status;
use crate::values::{Job, Link, Node, Operation};

pub const TIDY_AT: usize = 5;
pub const MOST_TIDIED: usize = 20;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Mess {
    pub duplicates: Vec<Vec<Node>>,
    pub moot: Vec<Node>,
    pub contradicted: Vec<Node>,
}

impl Mess {
    #[must_use]
    pub const fn items(&self) -> usize {
        self.duplicates.len() + self.moot.len() + self.contradicted.len()
    }
}

#[must_use]
pub const fn messy(items: usize) -> bool {
    items >= TIDY_AT
}

#[must_use]
pub fn mess(nodes: &[Node], links: &[Link], similar: &[(String, String)]) -> Mess {
    Mess {
        duplicates: duplicates(nodes, similar),
        moot: moot(nodes, links),
        contradicted: contradictions(nodes, links)
            .into_iter()
            .filter(|node| node.status.current())
            .cloned()
            .collect(),
    }
}

#[must_use]
pub fn duplicates(nodes: &[Node], similar: &[(String, String)]) -> Vec<Vec<Node>> {
    let holding: Vec<&Node> = nodes
        .iter()
        .filter(|node| node.kind == Kind::Finding && node.status.current())
        .collect();
    let by_id: BTreeMap<&str, &Node> = holding.iter().map(|node| (node.id.as_str(), *node)).collect();
    let mut near: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
    for (left, right) in similar {
        let (Some(one), Some(other)) = (by_id.get(left.as_str()), by_id.get(right.as_str())) else {
            continue;
        };
        if one.id != other.id && one.area == other.area {
            near.entry(&one.id).or_default().push(&other.id);
            near.entry(&other.id).or_default().push(&one.id);
        }
    }
    let mut seen: BTreeSet<&str> = BTreeSet::new();
    let mut sets = Vec::new();
    for node in &holding {
        if !near.contains_key(node.id.as_str()) || seen.contains(node.id.as_str()) {
            continue;
        }
        let mut members: BTreeSet<&str> = BTreeSet::new();
        let mut open = vec![node.id.as_str()];
        while let Some(id) = open.pop() {
            if members.insert(id) {
                open.extend(near.get(id).into_iter().flatten());
            }
        }
        sets.push(
            holding
                .iter()
                .filter(|member| members.contains(member.id.as_str()))
                .map(|member| (*member).clone())
                .collect(),
        );
        seen.extend(members);
    }
    sets
}

#[must_use]
pub fn moot(nodes: &[Node], parts: &[Link]) -> Vec<Node> {
    let goals: BTreeMap<&str, Status> = nodes
        .iter()
        .filter(|node| node.kind == Kind::Goal)
        .map(|node| (node.id.as_str(), node.status))
        .collect();
    let mut ended: BTreeSet<&str> = BTreeSet::new();
    let mut running: BTreeSet<&str> = BTreeSet::new();
    for link in parts.iter().filter(|link| link.relation == Relation::PartOf) {
        match goals.get(link.target.as_str()) {
            Some(Status::Met | Status::Dropped) => ended.insert(link.source.as_str()),
            Some(_) => running.insert(link.source.as_str()),
            None => continue,
        };
    }
    nodes
        .iter()
        .filter(|node| {
            let id = node.id.as_str();
            node.kind == Kind::Task && node.status == Status::Open && ended.contains(id) && !running.contains(id)
        })
        .cloned()
        .collect()
}

#[must_use]
pub fn changed(jobs: &[Job], newest: i64) -> bool {
    jobs.iter()
        .filter(|job| job.profile == TIDY.name && job.ended_at > 0)
        .map(|job| job.ended_seq)
        .max()
        .is_none_or(|ended| newest > ended)
}

#[must_use]
pub const fn tidies(operation: Operation) -> bool {
    matches!(operation, Operation::Status | Operation::Retract | Operation::Supersede)
}
