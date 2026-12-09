use std::collections::BTreeMap;

use hypha_domain::answers::Failure;
use hypha_domain::jobs::{awaits_review, reviews};
use hypha_domain::kinds::Kind;
use hypha_domain::policy::Policy;
use hypha_domain::relations::Relation;
use hypha_domain::render::jobs::under_review;
use hypha_domain::statuses::Status;
use hypha_domain::tidy::outlived;
use hypha_domain::values::{Job, Node};
use hypha_store::Ledger;

use crate::graph::{inward, of_kind, outward};
use crate::ready::live;
use crate::verbs::show::displayed;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pending {
    pub task: Node,
    pub findings: Vec<Node>,
}

pub fn awaiting_review(ledger: &Ledger<'_>, now: i64, policy: &Policy) -> Result<Vec<Node>, Failure> {
    let live = live(ledger, now)?;
    let mut waiting: Vec<Node> = Vec::new();
    for finding in ledger.nodes(&of_kind(Kind::Finding, Some(Status::Stated)))? {
        let tasks = settled(ledger, &finding)?;
        let Some(task) = tasks.first().cloned() else {
            continue;
        };
        let known = waiting.iter().any(|each| each.id == task.id);
        if !known && awaits_review(&finding, &jobs(ledger, &tasks)?, &live, policy.reviews) {
            waiting.push(task);
        }
    }
    Ok(waiting)
}

pub fn pending(ledger: &Ledger<'_>, now: i64, policy: &Policy) -> Result<Option<Pending>, Failure> {
    let Some(task) = awaiting_review(ledger, now, policy)?.into_iter().next() else {
        return Ok(None);
    };
    let mut findings = inward(ledger, &task.id, Relation::DerivedFrom)?;
    findings.retain(|each| each.kind == Kind::Finding && each.status == Status::Stated);
    Ok(Some(Pending { task, findings }))
}

pub fn awaiting(ledger: &Ledger<'_>, policy: &Policy) -> Result<BTreeMap<String, usize>, Failure> {
    let mut counts = BTreeMap::new();
    for finding in ledger.nodes(&of_kind(Kind::Finding, Some(Status::Stated)))? {
        let tasks = settled(ledger, &finding)?;
        if reviews(&finding, &jobs(ledger, &tasks)?) >= policy.reviews {
            continue;
        }
        for task in tasks {
            *counts.entry(task.id).or_default() += 1;
        }
    }
    Ok(counts)
}

fn jobs(ledger: &Ledger<'_>, tasks: &[Node]) -> Result<Vec<Job>, Failure> {
    let mut all = Vec::new();
    for task in tasks {
        all.extend(ledger.jobs_of(&task.id)?);
    }
    Ok(all)
}

pub fn matter(ledger: &Ledger<'_>, pending: &Pending, now: i64) -> Result<String, Failure> {
    let mut shown = under_review(&pending.task);
    for finding in &pending.findings {
        shown.push('\n');
        shown.push_str(&displayed(ledger, finding.clone(), None, now)?);
    }
    Ok(shown)
}

fn settled(ledger: &Ledger<'_>, finding: &Node) -> Result<Vec<Node>, Failure> {
    let mut sources = outward(ledger, &finding.id, Relation::DerivedFrom)?;
    sources.retain(|source| source.kind == Kind::Task && source.status.settled());
    let mut serving = Vec::new();
    for task in sources {
        let aims: Vec<Status> = outward(ledger, &task.id, Relation::PartOf)?
            .into_iter()
            .filter(|aim| aim.kind == Kind::Goal)
            .map(|aim| aim.status)
            .collect();
        if !outlived(&aims) {
            serving.push(task);
        }
    }
    Ok(serving)
}
