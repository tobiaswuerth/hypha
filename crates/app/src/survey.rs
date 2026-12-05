use std::collections::BTreeMap;

use hypha_domain::answers::Failure;
use hypha_domain::audit::{Concern, Survey, audit};
use hypha_domain::drive::drive;
use hypha_domain::kinds::Kind;
use hypha_domain::policy::policy;
use hypha_domain::relations::Relation;
use hypha_domain::statuses::Status;
use hypha_domain::values::{Change, Operation};
use hypha_store::{Filter, Ledger};

use crate::HUMAN;
use crate::graph::last_checkpoint;
use crate::ready::stalled;
use crate::review::{left_marked, marking, reviewed};

pub const SURVEYED: [Relation; 6] = [
    Relation::Blocks,
    Relation::DerivedFrom,
    Relation::PartOf,
    Relation::Supports,
    Relation::Opposes,
    Relation::Tests,
];

pub fn concerns(ledger: &Ledger<'_>, actor: &str, now: i64) -> Result<Vec<Concern>, Failure> {
    Ok(audit(&survey(ledger, actor, now)?))
}

pub fn survey(ledger: &Ledger<'_>, actor: &str, now: i64) -> Result<Survey, Failure> {
    let nodes = ledger.nodes(&Filter::default())?;
    let mut links = Vec::new();
    for relation in SURVEYED {
        links.extend(ledger.links_by(relation)?);
    }
    let settings = ledger.settings()?;
    let mut causes = BTreeMap::new();
    let mut verified = BTreeMap::new();
    let mut checkpoints = BTreeMap::new();
    let mut reviews = BTreeMap::new();
    let mut marks = BTreeMap::new();
    let mut stuck = BTreeMap::new();
    let (driven, rules) = (drive(&settings).on, policy(&settings));
    for node in &nodes {
        let id = node.id.clone();
        if node.kind == Kind::Finding && node.status == Status::Stated {
            reviews.extend(reviewed(ledger, node)?.map(|count| (id.clone(), count)));
        }
        if node.review {
            causes.extend(marking(ledger, &id)?.map(|change| (id.clone(), change.detail)));
            marks.insert(id.clone(), left_marked(ledger, node)?);
        }
        if node.status == Status::Verified {
            verified.extend(last(ledger, &id, Operation::Verify)?.map(|detail| (id.clone(), detail)));
        }
        if node.kind == Kind::Task && node.status == Status::Open {
            let stall = stalled(ledger, &id, rules.attempts)?;
            stuck.extend(
                stall
                    .filter(|stall| stall.seen || !driven)
                    .map(|stall| (id.clone(), stall.runs)),
            );
        }
        if node.status == Status::Claimed {
            checkpoints.extend(last_checkpoint(ledger, &id)?.map(|at| (id.clone(), at)));
        }
    }
    Ok(Survey {
        nodes,
        links,
        causes,
        verified,
        checkpoints,
        reviews,
        marks,
        stuck,
        actor: actor.to_owned(),
        human: actor == HUMAN,
        driven,
        policy: rules,
        now,
    })
}

fn last(ledger: &Ledger<'_>, id: &str, operation: Operation) -> Result<Option<String>, Failure> {
    let history: Vec<Change> = ledger.history(id)?;
    Ok(history
        .into_iter()
        .rev()
        .find(|change| change.operation == operation)
        .map(|change| change.detail))
}
