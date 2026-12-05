use std::collections::BTreeMap;

use hypha_domain::answers::Failure;
use hypha_domain::jobs::{awaits_review, reviews};
use hypha_domain::kinds::Kind;
use hypha_domain::policy::Policy;
use hypha_domain::relations::Relation;
use hypha_domain::render::jobs::under_review;
use hypha_domain::statuses::Status;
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

pub fn pending(ledger: &Ledger<'_>, now: i64, policy: &Policy) -> Result<Option<Pending>, Failure> {
    let live = live(ledger, now)?;
    for finding in ledger.nodes(&of_kind(Kind::Finding, Some(Status::Stated)))? {
        let tasks = settled(ledger, &finding)?;
        let Some(task) = tasks.first().cloned() else {
            continue;
        };
        if !awaits_review(&finding, &jobs(ledger, &tasks)?, &live, policy.reviews) {
            continue;
        }
        let mut findings = inward(ledger, &task.id, Relation::DerivedFrom)?;
        findings.retain(|each| each.kind == Kind::Finding && each.status == Status::Stated);
        return Ok(Some(Pending { task, findings }));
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
    Ok(sources)
}
