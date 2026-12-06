use crate::jobs::{FRUITLESS, saw};
use crate::relations::Relation;
use crate::values::{Change, Job, Link, Operation};

pub const SHAPING_FIELDS: [&str; 3] = ["title", "body", "criterion"];

#[derive(Debug, Clone, Copy)]
pub struct Record<'a> {
    pub task: &'a str,
    pub jobs: &'a [Job],
    pub history: &'a [Change],
    pub links: &'a [Link],
    pub rounds: &'a [Job],
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Stall {
    pub runs: usize,
    pub seen: bool,
}

#[must_use]
pub fn reshaped(task: &str, history: &[Change], links: &[Link]) -> i64 {
    let edits = history
        .iter()
        .filter(|change| reshapes(change))
        .map(|change| change.seq);
    let linked = links
        .iter()
        .filter(|link| link.target == task && matches!(link.relation, Relation::PartOf | Relation::Blocks))
        .map(|link| link.seq);
    edits.chain(linked).max().unwrap_or_default()
}

fn reshapes(change: &Change) -> bool {
    match change.operation {
        Operation::Status => true,
        Operation::Edit => change
            .detail
            .split(',')
            .any(|field| SHAPING_FIELDS.contains(&field.trim())),
        _ => false,
    }
}

#[must_use]
pub fn stalled(record: &Record<'_>, attempts: usize) -> Option<Stall> {
    let since = reshaped(record.task, record.history, record.links);
    let tries: Vec<&Job> = record
        .jobs
        .iter()
        .filter(|job| job.node == record.task && job.started_seq >= since && failed(job))
        .collect();
    let last = tries.iter().max_by_key(|job| job.n)?;
    (tries.len() >= attempts).then(|| Stall {
        runs: tries.len(),
        seen: record.rounds.iter().any(|round| saw(round, last)),
    })
}

fn failed(job: &Job) -> bool {
    job.ended_at > 0 && FRUITLESS.iter().any(|yielded| job.result == yielded.name())
}
