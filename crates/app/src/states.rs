use std::collections::{BTreeMap, BTreeSet};

use hypha_domain::answers::Failure;
use hypha_domain::jobs::run_of;
use hypha_domain::kinds::Kind;
use hypha_domain::policy::Policy;
use hypha_domain::relations::Relation;
use hypha_domain::states::{Facts, TaskState, state};
use hypha_domain::statuses::Status;
use hypha_domain::tidy::{moot, parked};
use hypha_domain::values::{Link, Node};
use hypha_store::Ledger;

use crate::graph::of_kind;
use crate::ready::{holders, left_unfinished, live, stalled, unsettled};
use crate::review::awaiting;
use crate::waits::cycles;

pub fn states(ledger: &Ledger<'_>, now: i64, policy: &Policy) -> Result<BTreeMap<String, TaskState>, Failure> {
    let tasks = ledger.nodes(&of_kind(Kind::Task, None))?;
    let blocks = ledger.blocks()?;
    let parts = ledger.links_by(Relation::PartOf)?;
    let live = live(ledger, now)?;
    let holders = holders(&blocks, &parts, &unsettled(&tasks));
    let (mooted, shelved) = standing(ledger, &tasks, &parts)?;
    let reviewing = awaiting(ledger, policy)?;
    let circles = circles(ledger)?;
    let mut states = BTreeMap::new();
    for task in &tasks {
        let active = matches!(task.status, Status::Open | Status::Claimed);
        let jobs = if active { ledger.jobs_of(&task.id)? } else { Vec::new() };
        let blockers = holders.get(task.id.as_str()).map_or_default(Vec::as_slice);
        let stall = if active {
            stalled(ledger, &task.id, policy.attempts)?
        } else {
            None
        };
        let facts = Facts {
            blockers,
            circle: circles.get(task.id.as_str()).map_or_default(Vec::as_slice),
            run: run_of(&task.id, &jobs, &live),
            moot: mooted.contains(&task.id),
            parked: shelved.contains(&task.id),
            unfinished: active && left_unfinished(ledger, &task.id)?,
            stuck: stall.map_or(0, |stall| stall.runs),
            findings: reviewing.get(&task.id).copied().unwrap_or_default(),
        };
        states.insert(task.id.clone(), state(task, &facts, now));
    }
    Ok(states)
}

fn circles(ledger: &Ledger<'_>) -> Result<BTreeMap<String, Vec<String>>, Failure> {
    let mut circles = BTreeMap::new();
    for deadlock in cycles(ledger)? {
        for member in &deadlock.members {
            let alone = deadlock.members.len() == 1;
            let others = deadlock
                .members
                .iter()
                .filter(|other| alone || *other != member)
                .cloned()
                .collect();
            circles.insert(member.clone(), others);
        }
    }
    Ok(circles)
}

fn standing(
    ledger: &Ledger<'_>,
    tasks: &[Node],
    parts: &[Link],
) -> Result<(BTreeSet<String>, BTreeSet<String>), Failure> {
    let mut nodes = ledger.nodes(&of_kind(Kind::Goal, None))?;
    nodes.extend(tasks.iter().filter(|task| task.status == Status::Open).cloned());
    let ids = |found: Vec<Node>| found.into_iter().map(|task| task.id).collect();
    Ok((ids(moot(&nodes, parts)), ids(parked(&nodes, parts))))
}
