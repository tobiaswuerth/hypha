use std::collections::{BTreeMap, BTreeSet};

use hypha_domain::answers::Failure;
use hypha_domain::jobs::{in_run, unfinished};
use hypha_domain::kinds::Kind;
use hypha_domain::ranking::{Candidate, rank, ready};
use hypha_domain::relations::Relation;
use hypha_domain::render::agenda::Blocked;
use hypha_domain::statuses::Status;
use hypha_domain::tidy::{moot, parked};
use hypha_domain::values::{Link, Node};
use hypha_store::{Filter, Ledger};

use crate::graph::{inward, of_kind};

pub const NO_NODE: &str = "";

pub fn live(ledger: &Ledger<'_>, now: i64) -> Result<Vec<String>, Failure> {
    Ok(ledger.runs(now)?.into_iter().map(|run| run.name).collect())
}

pub fn candidates(ledger: &Ledger<'_>, actor: &str, now: i64) -> Result<Vec<Candidate>, Failure> {
    let busy = others(ledger, actor, now)?;
    let live = live(ledger, now)?;
    let open = ledger.nodes(&tasks(Status::Open))?;
    let claimed = ledger.nodes(&tasks(Status::Claimed))?;
    let blocks = ledger.blocks()?;
    let parts = ledger.links_by(Relation::PartOf)?;
    let unsettled = unsettled(ledger, &open, &claimed)?;
    let mooted = mooted(ledger, &open, &parts)?;
    let blockers = holders(&blocks, &parts, &unsettled);
    let unblocking = unblocking(&blocks, &open);
    let mut candidates = Vec::new();
    for task in open.into_iter().chain(claimed) {
        let waiting = blockers.get(task.id.as_str()).map_or_default(Vec::as_slice);
        if mooted.contains(&task.id) || !ready(&task, waiting, actor, now) || withheld(ledger, &task.id, &live)? {
            continue;
        }
        let unblocks = unblocking.get(task.id.as_str()).copied().unwrap_or_default();
        let neighbours = busy
            .iter()
            .filter(|other| !task.area.is_empty() && other.area == task.area)
            .filter_map(|other| other.claim.as_ref())
            .map(|claim| claim.owner.clone())
            .collect();
        candidates.push(Candidate {
            task,
            unblocks,
            neighbours,
        });
    }
    Ok(rank(candidates, now))
}

fn unsettled(ledger: &Ledger<'_>, open: &[Node], claimed: &[Node]) -> Result<Vec<Node>, Failure> {
    let later = ledger.nodes(&tasks(Status::Later))?;
    Ok(open.iter().chain(claimed).chain(&later).cloned().collect())
}

fn mooted(ledger: &Ledger<'_>, open: &[Node], parts: &[Link]) -> Result<BTreeSet<String>, Failure> {
    let mut nodes = ledger.nodes(&of_kind(Kind::Goal, None))?;
    nodes.extend(open.iter().cloned());
    let idle = moot(&nodes, parts).into_iter().chain(parked(&nodes, parts));
    Ok(idle.map(|task| task.id).collect())
}

fn withheld(ledger: &Ledger<'_>, task: &str, live: &[String]) -> Result<bool, Failure> {
    Ok(in_run(task, &ledger.jobs_of(task)?, live) || left_unfinished(ledger, task)?)
}

pub fn left_unfinished(ledger: &Ledger<'_>, task: &str) -> Result<bool, Failure> {
    let parts = inward(ledger, task, Relation::PartOf)?;
    let rounds = ledger.jobs_of(NO_NODE)?;
    Ok(unfinished(task, &ledger.jobs_of(task)?, &parts, &rounds))
}

pub fn others(ledger: &Ledger<'_>, actor: &str, now: i64) -> Result<Vec<Node>, Failure> {
    let live = ledger.live_claims(now)?;
    Ok(live
        .into_iter()
        .filter(|task| task.claim.as_ref().is_some_and(|claim| claim.owner != actor))
        .collect())
}

fn tasks(status: Status) -> Filter {
    of_kind(Kind::Task, Some(status))
}

fn holders<'a>(blocks: &'a [(Link, Node)], parts: &'a [Link], unsettled: &[Node]) -> BTreeMap<&'a str, Vec<Node>> {
    let mut holders: BTreeMap<&str, Vec<Node>> = BTreeMap::new();
    for (link, blocker) in blocks {
        holders.entry(link.target.as_str()).or_default().push(blocker.clone());
    }
    let tasks: BTreeMap<&str, &Node> = unsettled.iter().map(|task| (task.id.as_str(), task)).collect();
    for link in parts {
        if let Some(part) = tasks.get(link.source.as_str()) {
            holders.entry(link.target.as_str()).or_default().push((*part).clone());
        }
    }
    holders
}

pub fn holders_of(ledger: &Ledger<'_>, task: &str) -> Result<Vec<Node>, Failure> {
    let mut holders = ledger.blockers(task)?;
    holders.extend(
        inward(ledger, task, Relation::PartOf)?
            .into_iter()
            .filter(|part| part.kind == Kind::Task),
    );
    Ok(holders)
}

fn unblocking<'a>(blocks: &'a [(Link, Node)], open: &[Node]) -> BTreeMap<&'a str, usize> {
    let waiting: BTreeSet<&str> = open.iter().map(|task| task.id.as_str()).collect();
    let mut unblocking: BTreeMap<&str, usize> = BTreeMap::new();
    for (link, _) in blocks.iter().filter(|(link, _)| waiting.contains(link.target.as_str())) {
        *unblocking.entry(link.source.as_str()).or_default() += 1;
    }
    unblocking
}

pub fn blocked(ledger: &Ledger<'_>) -> Result<Vec<Blocked>, Failure> {
    let blocks = ledger.blocks()?;
    let parts = ledger.links_by(Relation::PartOf)?;
    let open = ledger.nodes(&tasks(Status::Open))?;
    let claimed = ledger.nodes(&tasks(Status::Claimed))?;
    let unsettled = unsettled(ledger, &open, &claimed)?;
    let blockers = holders(&blocks, &parts, &unsettled);
    let mut blocked = Vec::new();
    for task in open {
        let mut waiting = blockers.get(task.id.as_str()).cloned().unwrap_or_default();
        waiting.retain(|blocker| !blocker.status.settled());
        if !waiting.is_empty() {
            blocked.push(Blocked {
                task,
                blockers: waiting,
            });
        }
    }
    Ok(blocked)
}
