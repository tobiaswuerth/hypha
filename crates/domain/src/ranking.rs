use core::cmp::Reverse;
use std::collections::BTreeSet;

use crate::ago::{HOUR, lease};
use crate::kinds::Kind;
use crate::render::lists::DOT;
use crate::statuses::Status;
use crate::values::{Claim, Node};

pub const GRACE_SECONDS: i64 = 300;
pub const STALE_SECONDS: i64 = 3_600;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Candidate {
    pub task: Node,
    pub unblocks: usize,
    pub neighbours: Vec<String>,
}

#[must_use]
pub fn live(claim: &Claim, now: i64) -> bool {
    claim.lease_until.saturating_add(GRACE_SECONDS) > now
}

#[must_use]
pub fn stale(claim: &Claim, checkpoint: Option<i64>, now: i64) -> bool {
    let active = checkpoint.map_or(claim.taken_at, |at| at.max(claim.taken_at));
    now.saturating_sub(active) >= STALE_SECONDS
}

#[must_use]
pub fn ready(task: &Node, blockers: &[Node], actor: &str, now: i64) -> bool {
    let free = match (task.status, &task.claim) {
        (Status::Open, _) => true,
        (Status::Claimed, Some(claim)) => claim.owner != actor && !live(claim, now),
        _ => false,
    };
    task.kind == Kind::Task && free && blockers.iter().all(|blocker| blocker.status.settled())
}

#[must_use]
pub fn rank(candidates: Vec<Candidate>, now: i64) -> Vec<Candidate> {
    let mut ranked = candidates;
    ranked.sort_by_key(|candidate| {
        let task = &candidate.task;
        (
            task.status == Status::Claimed,
            task.priority,
            Reverse(candidate.unblocks),
            candidate.neighbours.len(),
            Reverse(hours(task, now)),
            task.created_seq,
        )
    });
    ranked
}

#[must_use]
pub fn reasons(candidate: &Candidate, now: i64) -> String {
    let task = &candidate.task;
    let mut parts = vec![format!("p{}", task.priority)];
    if candidate.unblocks > 0 {
        parts.push(format!("unblocks {}", candidate.unblocks));
    }
    let names: BTreeSet<&str> = candidate.neighbours.iter().map(String::as_str).collect();
    if !names.is_empty() {
        parts.push(format!(
            "{} in area",
            names.into_iter().collect::<Vec<&str>>().join(", ")
        ));
    }
    let age = hours(task, now);
    if age > 0 {
        parts.push(format!("{age} h old"));
    }
    if let Some(claim) = &task.claim {
        parts.push(format!("claim of {} {}", claim.owner, lease(claim.lease_until, now)));
    }
    parts.join(DOT)
}

fn hours(task: &Node, now: i64) -> i64 {
    now.saturating_sub(task.created_at).max(0) / HOUR
}
