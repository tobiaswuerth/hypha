use hypha_domain::answers::Failure;
use hypha_domain::jobs::{awaits_review, reviews};
use hypha_domain::kinds::Kind;
use hypha_domain::relations::Relation;
use hypha_domain::render::jobs::under_review;
use hypha_domain::statuses::Status;
use hypha_domain::values::Node;
use hypha_store::Ledger;

use crate::graph::{inward, of_kind, outward};
use crate::ready::live;
use crate::verbs::show::displayed;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pending {
    pub task: Node,
    pub findings: Vec<Node>,
}

pub fn pending(ledger: &Ledger<'_>, now: i64) -> Result<Option<Pending>, Failure> {
    let live = live(ledger, now)?;
    for finding in ledger.nodes(&of_kind(Kind::Finding, Some(Status::Stated)))? {
        for task in settled(ledger, &finding)? {
            if !awaits_review(&finding, &ledger.jobs_of(&task.id)?, &live) {
                continue;
            }
            let mut findings = inward(ledger, &task.id, Relation::DerivedFrom)?;
            findings.retain(|each| each.kind == Kind::Finding && each.status == Status::Stated);
            return Ok(Some(Pending { task, findings }));
        }
    }
    Ok(None)
}

pub fn reviewed(ledger: &Ledger<'_>, finding: &Node, live: &[String]) -> Result<Option<usize>, Failure> {
    let mut counts = Vec::new();
    for task in settled(ledger, finding)? {
        counts.push(reviews(finding, &ledger.jobs_of(&task.id)?, live));
    }
    Ok(counts.into_iter().min())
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
