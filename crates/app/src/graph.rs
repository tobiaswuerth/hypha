use std::collections::BTreeSet;

use hypha_domain::answers::{Code, Failure};
use hypha_domain::ids::mint;
use hypha_domain::kinds::Kind;
use hypha_domain::relations::Relation;
use hypha_domain::statuses::Status;
use hypha_domain::values::{Change, EVERYONE, Node, Operation};
use hypha_domain::work::{self, claimed_since};
use hypha_store::{Filter, Ledger};

use crate::{Call, HUMAN};

pub fn known(ledger: &Ledger<'_>, id: &str) -> Result<Node, Failure> {
    ledger
        .node(id)?
        .ok_or_else(|| Failure::new(Code::Missing, format!("no node {id}: find its id with hypha find")))
}

pub fn log(
    ledger: &mut Ledger<'_>,
    call: &Call,
    entity: &str,
    operation: Operation,
    detail: String,
) -> Result<i64, Failure> {
    let change = Change {
        seq: 0,
        at: call.now,
        actor: call.actor.clone(),
        entity: entity.to_owned(),
        operation,
        detail,
    };
    ledger.append(&change)
}

pub fn create(
    ledger: &mut Ledger<'_>,
    call: &Call,
    draft: &Node,
    operation: Operation,
    ordinal: usize,
) -> Result<Node, Failure> {
    let seq = ledger.newest()?.saturating_add(1);
    let mut attempt = 0;
    loop {
        let node = Node {
            id: mint(draft.kind, call.entropy, ordinal, attempt)?,
            author: call.actor.clone(),
            created_at: call.now,
            created_seq: seq,
            updated_at: call.now,
            ..draft.clone()
        };
        if ledger.insert_node(&node)? {
            log(ledger, call, &node.id, operation, String::new())?;
            return Ok(node);
        }
        attempt += 1;
    }
}

pub fn recipients(ledger: &Ledger<'_>) -> Result<Vec<String>, Failure> {
    let mut names: BTreeSet<String> = ledger.agents()?.into_iter().map(|agent| agent.name).collect();
    names.extend([HUMAN.to_owned(), EVERYONE.to_owned()]);
    Ok(names.into_iter().collect())
}

pub fn derived(ledger: &Ledger<'_>, id: &str) -> Result<Vec<Node>, Failure> {
    let links = ledger.links(id)?;
    Ok(links
        .into_iter()
        .filter(|(link, _)| link.source == id && link.relation == Relation::DerivedFrom)
        .map(|(_, source)| source)
        .collect())
}

pub fn last_checkpoint(ledger: &Ledger<'_>, task: &str) -> Result<Option<i64>, Failure> {
    let checkpoints = ledger.checkpoints(task)?;
    Ok(work::last_checkpoint(&checkpoints).map(|checkpoint| checkpoint.at))
}

pub fn successor(ledger: &Ledger<'_>, target: &Node) -> Result<Option<String>, Failure> {
    let links = ledger.links(&target.id)?;
    Ok(links
        .into_iter()
        .find(|(link, _)| link.relation == Relation::Supersedes && link.target == target.id)
        .map(|(link, _)| link.source))
}

pub fn inward(ledger: &Ledger<'_>, target: &str, relation: Relation) -> Result<Vec<Node>, Failure> {
    let links = ledger.links(target)?;
    Ok(links
        .into_iter()
        .filter(|(link, _)| link.relation == relation && link.target == target)
        .map(|(_, source)| source)
        .collect())
}

pub fn outward(ledger: &Ledger<'_>, source: &str, relation: Relation) -> Result<Vec<Node>, Failure> {
    let links = ledger.links(source)?;
    Ok(links
        .into_iter()
        .filter(|(link, _)| link.relation == relation && link.source == source)
        .map(|(_, target)| target)
        .collect())
}

pub fn claimed_seq(ledger: &Ledger<'_>, task: &str) -> Result<i64, Failure> {
    Ok(claimed_since(&ledger.history(task)?))
}

#[must_use]
pub fn of_kind(kind: Kind, status: Option<Status>) -> Filter {
    Filter {
        kind: Some(kind),
        status,
        ..Filter::default()
    }
}
