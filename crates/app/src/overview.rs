use std::collections::BTreeSet;

use hypha_domain::ago::since;
use hypha_domain::answers::Failure;
use hypha_domain::kinds::Kind;
use hypha_domain::overview::{binds, cited, current, due, entry, sourced};
use hypha_domain::policy::Policy;
use hypha_domain::statuses::Status;
use hypha_domain::tidy::Project;
use hypha_domain::values::Node;
use hypha_store::Ledger;

use crate::graph::of_kind;

fn latest(ledger: &Ledger<'_>) -> Result<Option<Node>, Failure> {
    let summaries = ledger.nodes(&of_kind(Kind::Summary, Some(Status::Current)))?;
    Ok(current(&summaries).cloned())
}

fn runs_since(ledger: &Ledger<'_>, summary: Option<&Node>, after: i64) -> Result<usize, Failure> {
    ledger.jobs_from(summary.map_or(0, |node| node.created_seq), after)
}

pub fn project(ledger: &Ledger<'_>, policy: &Policy) -> Result<Option<Project>, Failure> {
    let previous = latest(ledger)?;
    let tried = runs_since(ledger, previous.as_ref(), ledger.overview_job()?)?;
    if !due(policy.overview, tried) {
        return Ok(None);
    }
    let runs = runs_since(ledger, previous.as_ref(), 0)?;
    let goals = ledger.nodes(&of_kind(Kind::Goal, None))?;
    Ok(Some(Project { previous, runs, goals }))
}

pub fn introduced(ledger: &Ledger<'_>, now: i64) -> Result<Option<String>, Failure> {
    let Some(summary) = latest(ledger)? else {
        return Ok(None);
    };
    let runs = runs_since(ledger, Some(&summary), 0)?.saturating_sub(1);
    Ok(Some(entry(&summary, runs, &since(summary.created_at, now))))
}

pub fn grounded(ledger: &Ledger<'_>, actor: &str, draft: &Node) -> Result<(), Failure> {
    if !binds(actor, draft) {
        return Ok(());
    }
    let mut known = BTreeSet::new();
    for id in cited(&draft.body) {
        if ledger.node(id)?.is_some() {
            known.insert(id.to_owned());
        }
    }
    sourced(&draft.body, &known)
}
