use std::collections::BTreeMap;

use hypha_domain::answers::Failure;
use hypha_domain::audit::{Concern, Survey, audit};
use hypha_domain::drive::drive;
use hypha_domain::kinds::Kind;
use hypha_domain::planning::PLAN;
use hypha_domain::policy::policy;
use hypha_domain::relations::Relation;
use hypha_domain::statuses::Status;
use hypha_domain::values::Operation;
use hypha_store::{Filter, Ledger};

use crate::HUMAN;
use crate::graph::last_checkpoint;
use crate::plan::unmet;
use crate::records::Records;
use crate::tidy::marking;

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
    let mut stuck = BTreeMap::new();
    let (driven, rules) = (drive(&settings).on, policy(&settings));
    let records = Records::read(ledger)?;
    let verifications = verifications(ledger)?;
    for node in &nodes {
        let id = node.id.clone();
        if node.review {
            causes.extend(marking(ledger, &id)?.map(|change| (id.clone(), change.detail)));
        }
        if node.status == Status::Verified {
            verified.extend(verifications.get(&id).map(|detail| (id.clone(), detail.clone())));
        }
        if node.kind == Kind::Task && node.status == Status::Open {
            let stall = records.stalled(&id, rules.attempts);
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
    let mut left = BTreeMap::new();
    if driven {
        for (goal, rounds) in unmet(ledger)? {
            if rounds > 1 {
                left.insert(goal.goal.id, rounds);
            }
        }
    }
    Ok(Survey {
        nodes,
        links,
        causes,
        verified,
        checkpoints,
        stuck,
        unmet: left,
        actor: actor.to_owned(),
        human: actor == HUMAN,
        driven,
        round: ledger.lease(PLAN)?,
        now,
    })
}

fn verifications(ledger: &Ledger<'_>) -> Result<BTreeMap<String, String>, Failure> {
    let verified = Filter {
        status: Some(Status::Verified),
        ..Filter::default()
    };
    Ok(ledger
        .histories(&verified)?
        .into_iter()
        .filter(|change| change.operation == Operation::Verify)
        .map(|change| (change.entity, change.detail))
        .collect())
}
