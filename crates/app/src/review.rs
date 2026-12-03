use hypha_domain::answers::Failure;
use hypha_domain::kinds::Kind;
use hypha_domain::profiles::REVIEW;
use hypha_domain::relations::Relation;
use hypha_domain::render::jobs::under_review;
use hypha_domain::statuses::Status;
use hypha_domain::values::Node;
use hypha_store::Ledger;

use crate::graph::{inward, of_kind, outward};
use crate::verbs::show::displayed;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pending {
    pub task: Node,
    pub findings: Vec<Node>,
}

pub fn pending(ledger: &Ledger<'_>) -> Result<Option<Pending>, Failure> {
    for finding in ledger.nodes(&of_kind(Kind::Finding, Some(Status::Stated)))? {
        for task in outward(ledger, &finding.id, Relation::DerivedFrom)? {
            if task.kind != Kind::Task || !task.status.settled() || reviewed(ledger, &task, &finding)? {
                continue;
            }
            let mut findings = inward(ledger, &task.id, Relation::DerivedFrom)?;
            findings.retain(|each| each.kind == Kind::Finding && each.status == Status::Stated);
            return Ok(Some(Pending { task, findings }));
        }
    }
    Ok(None)
}

pub fn matter(ledger: &Ledger<'_>, pending: &Pending, now: i64) -> Result<String, Failure> {
    let mut shown = under_review(&pending.task);
    for finding in &pending.findings {
        shown.push('\n');
        shown.push_str(&displayed(ledger, finding.clone(), None, now)?);
    }
    Ok(shown)
}

fn reviewed(ledger: &Ledger<'_>, task: &Node, finding: &Node) -> Result<bool, Failure> {
    let jobs = ledger.jobs_of(&task.id)?;
    Ok(jobs
        .iter()
        .any(|job| job.profile == REVIEW.name && job.started_at >= finding.created_at))
}
