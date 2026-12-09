use std::collections::{BTreeMap, BTreeSet};

use crate::audit::contradictions;
use crate::kinds::Kind;
use crate::limits::SUMMARY_AFTER;
use crate::marks::gone;
use crate::places::{ended, loose};
use crate::policy::Policy;
use crate::profiles::TIDY;
use crate::relations::Relation;
use crate::statuses::Status;
use crate::summaries::{areas, overdue};
use crate::values::{Change, Job, Link, Node, Operation};

pub const REVIEW_CLEARED: &str = "review cleared";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Marked {
    pub node: Node,
    pub cause: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Behind {
    pub area: String,
    pub summary: Option<Node>,
    pub newer: usize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Project {
    pub previous: Option<Node>,
    pub runs: usize,
    pub goals: Vec<Node>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Mess {
    pub duplicates: Vec<Vec<Node>>,
    pub moot: Vec<Node>,
    pub contradicted: Vec<Node>,
    pub marked: Vec<Marked>,
    pub behind: Vec<Behind>,
    pub loose: Vec<Node>,
    pub project: Option<Project>,
}

impl Mess {
    #[must_use]
    pub const fn items(&self) -> usize {
        self.duplicates.len()
            + self.moot.len()
            + self.contradicted.len()
            + self.marked.len()
            + self.behind.len()
            + self.loose.len()
    }

    #[must_use]
    pub fn lag(&self) -> usize {
        self.behind.iter().map(|behind| behind.newer).max().unwrap_or_default()
    }
}

#[must_use]
pub const fn messy(items: usize, at: usize) -> bool {
    items >= at
}

#[must_use]
pub const fn crowded(items: usize, lag: usize, policy: &Policy) -> bool {
    items >= policy.tidy_at.saturating_mul(2) || lag >= SUMMARY_AFTER.value.saturating_mul(2)
}

#[must_use]
pub fn mess(
    nodes: &[Node],
    links: &[Link],
    similar: &[(String, String)],
    causes: &BTreeMap<String, String>,
    after: usize,
) -> Mess {
    Mess {
        duplicates: duplicates(nodes, similar),
        moot: moot(nodes, links),
        contradicted: contradictions(nodes, links)
            .into_iter()
            .filter(|node| node.status.current())
            .cloned()
            .collect(),
        marked: marked(nodes, causes),
        behind: behind(nodes, after),
        loose: loose(nodes, links),
        project: None,
    }
}

#[must_use]
pub fn behind(nodes: &[Node], after: usize) -> Vec<Behind> {
    areas(nodes)
        .into_iter()
        .filter_map(|area| {
            let (summary, newer) = overdue(nodes, area, after)?;
            Some(Behind {
                area: area.to_owned(),
                summary: summary.cloned(),
                newer,
            })
        })
        .collect()
}

#[must_use]
pub fn marked(nodes: &[Node], causes: &BTreeMap<String, String>) -> Vec<Marked> {
    nodes
        .iter()
        .filter(|node| node.review && !gone(node.status))
        .map(|node| Marked {
            node: node.clone(),
            cause: causes.get(&node.id).cloned().unwrap_or_default(),
        })
        .collect()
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
    of_goals(nodes, parts, outlived)
}

#[must_use]
pub fn outlived(aims: &[Status]) -> bool {
    !aims.is_empty() && aims.iter().all(|aim| ended(*aim))
}

#[must_use]
pub fn parked(nodes: &[Node], parts: &[Link]) -> Vec<Node> {
    of_goals(nodes, parts, |aims| {
        aims.contains(&Status::Later) && aims.iter().all(|aim| ended(*aim) || *aim == Status::Later)
    })
}

fn of_goals(nodes: &[Node], parts: &[Link], wanted: impl Fn(&[Status]) -> bool) -> Vec<Node> {
    let goals: BTreeMap<&str, Status> = nodes
        .iter()
        .filter(|node| node.kind == Kind::Goal)
        .map(|node| (node.id.as_str(), node.status))
        .collect();
    let mut aimed: BTreeMap<&str, Vec<Status>> = BTreeMap::new();
    for link in parts.iter().filter(|link| link.relation == Relation::PartOf) {
        if let Some(status) = goals.get(link.target.as_str()) {
            aimed.entry(link.source.as_str()).or_default().push(*status);
        }
    }
    nodes
        .iter()
        .filter(|node| {
            let aims = aimed.get(node.id.as_str()).map_or_default(Vec::as_slice);
            node.kind == Kind::Task && node.status == Status::Open && wanted(aims)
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
pub fn tidies(change: &Change) -> bool {
    match change.operation {
        Operation::Status | Operation::Retract | Operation::Supersede => true,
        Operation::Edit => change.detail == REVIEW_CLEARED,
        Operation::Add => Kind::of_id(&change.entity) == Some(Kind::Summary),
        Operation::Link => change.detail.split_whitespace().next() == Some(Relation::PartOf.name()),
        _ => false,
    }
}
