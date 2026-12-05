use std::collections::BTreeMap;

use hypha_domain::answers::Failure;
use hypha_domain::drive::drive;
use hypha_domain::jobs::{awaits_review, reviews};
use hypha_domain::kinds::Kind;
use hypha_domain::marks::{awaits_recheck, rechecks};
use hypha_domain::policy::Policy;
use hypha_domain::relations::Relation;
use hypha_domain::render::jobs::{under_mark, under_review};
use hypha_domain::statuses::Status;
use hypha_domain::values::{Change, Job, Node, Operation};
use hypha_store::{Filter, Ledger};

use crate::graph::{inward, of_kind, outward};
use crate::ready::live;
use crate::verbs::show::displayed;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Pending {
    Findings { task: Node, findings: Vec<Node> },
    Marked(Node),
}

impl Pending {
    #[must_use]
    pub const fn subject(&self) -> &Node {
        match self {
            Self::Findings { task, .. } => task,
            Self::Marked(node) => node,
        }
    }
}

pub fn pending(ledger: &Ledger<'_>, now: i64, policy: &Policy) -> Result<Option<Pending>, Failure> {
    let live = live(ledger, now)?;
    if let Some(found) = findings(ledger, &live, policy)? {
        return Ok(Some(found));
    }
    if !drive(&ledger.settings()?).on {
        return Ok(None);
    }
    for node in marked(ledger)? {
        let (seq, jobs) = (
            marking(ledger, &node.id)?.map_or(0, |change| change.seq),
            ledger.jobs_of(&node.id)?,
        );
        if awaits_recheck(&node, seq, &jobs, &live, policy.reviews) {
            return Ok(Some(Pending::Marked(node)));
        }
    }
    Ok(None)
}

fn findings(ledger: &Ledger<'_>, live: &[String], policy: &Policy) -> Result<Option<Pending>, Failure> {
    for finding in ledger.nodes(&of_kind(Kind::Finding, Some(Status::Stated)))? {
        let tasks = settled(ledger, &finding)?;
        let Some(task) = tasks.first().cloned() else {
            continue;
        };
        if !awaits_review(&finding, &jobs(ledger, &tasks)?, live, policy.reviews) {
            continue;
        }
        let mut findings = inward(ledger, &task.id, Relation::DerivedFrom)?;
        findings.retain(|each| each.kind == Kind::Finding && each.status == Status::Stated);
        return Ok(Some(Pending::Findings { task, findings }));
    }
    Ok(None)
}

pub fn awaiting(ledger: &Ledger<'_>, live: &[String], policy: &Policy) -> Result<BTreeMap<String, usize>, Failure> {
    let mut counts = BTreeMap::new();
    for finding in ledger.nodes(&of_kind(Kind::Finding, Some(Status::Stated)))? {
        let tasks = settled(ledger, &finding)?;
        if reviews(&finding, &jobs(ledger, &tasks)?, live) >= policy.reviews {
            continue;
        }
        for task in tasks {
            *counts.entry(task.id).or_default() += 1;
        }
    }
    Ok(counts)
}

pub fn reviewed(ledger: &Ledger<'_>, finding: &Node, live: &[String]) -> Result<Option<usize>, Failure> {
    let tasks = settled(ledger, finding)?;
    if tasks.is_empty() {
        return Ok(None);
    }
    Ok(Some(reviews(finding, &jobs(ledger, &tasks)?, live)))
}

pub fn left_marked(ledger: &Ledger<'_>, node: &Node, live: &[String]) -> Result<usize, Failure> {
    let seq = marking(ledger, &node.id)?.map_or(0, |change| change.seq);
    Ok(rechecks(node, seq, &ledger.jobs_of(&node.id)?, live))
}

pub fn marking(ledger: &Ledger<'_>, id: &str) -> Result<Option<Change>, Failure> {
    let history: Vec<Change> = ledger.history(id)?;
    Ok(history
        .into_iter()
        .rev()
        .find(|change| change.operation == Operation::Review))
}

fn marked(ledger: &Ledger<'_>) -> Result<Vec<Node>, Failure> {
    let nodes = ledger.nodes(&Filter::default())?;
    Ok(nodes.into_iter().rev().filter(|node| node.review).collect())
}

fn jobs(ledger: &Ledger<'_>, tasks: &[Node]) -> Result<Vec<Job>, Failure> {
    let mut all = Vec::new();
    for task in tasks {
        all.extend(ledger.jobs_of(&task.id)?);
    }
    Ok(all)
}

pub fn matter(ledger: &Ledger<'_>, pending: &Pending, now: i64) -> Result<String, Failure> {
    match pending {
        Pending::Findings { task, findings } => {
            let mut shown = under_review(task);
            for finding in findings {
                shown.push('\n');
                shown.push_str(&displayed(ledger, finding.clone(), None, now)?);
            }
            Ok(shown)
        }
        Pending::Marked(node) => {
            let cause = marking(ledger, &node.id)?.map_or_default(|change| change.detail);
            Ok(under_mark(node, &cause, &displayed(ledger, node.clone(), None, now)?))
        }
    }
}

fn settled(ledger: &Ledger<'_>, finding: &Node) -> Result<Vec<Node>, Failure> {
    let mut sources = outward(ledger, &finding.id, Relation::DerivedFrom)?;
    sources.retain(|source| source.kind == Kind::Task && source.status.settled());
    Ok(sources)
}
