use std::collections::{BTreeMap, BTreeSet};

use hypha_domain::answers::Failure;
use hypha_domain::kinds::Kind;
use hypha_domain::ranking::{Candidate, rank, ready};
use hypha_domain::render::agenda::Blocked;
use hypha_domain::statuses::Status;
use hypha_domain::values::{Link, Node};
use hypha_store::{Filter, Ledger};

use crate::graph::of_kind;

pub fn candidates(ledger: &Ledger<'_>, actor: &str, now: i64) -> Result<Vec<Candidate>, Failure> {
    let busy = others(ledger, actor, now)?;
    let open = ledger.nodes(&tasks(Status::Open))?;
    let claimed = ledger.nodes(&tasks(Status::Claimed))?;
    let blocks = ledger.blocks()?;
    let blockers = blockers(&blocks);
    let unblocking = unblocking(&blocks, &open);
    let mut candidates = Vec::new();
    for task in open.into_iter().chain(claimed) {
        let waiting = blockers.get(task.id.as_str()).map_or_default(Vec::as_slice);
        if !ready(&task, waiting, actor, now) {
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

fn blockers(blocks: &[(Link, Node)]) -> BTreeMap<&str, Vec<Node>> {
    let mut blockers: BTreeMap<&str, Vec<Node>> = BTreeMap::new();
    for (link, blocker) in blocks {
        blockers.entry(link.target.as_str()).or_default().push(blocker.clone());
    }
    blockers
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
    let blockers = blockers(&blocks);
    let mut blocked = Vec::new();
    for task in ledger.nodes(&tasks(Status::Open))? {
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
