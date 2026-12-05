use crate::profiles::WORK;
use crate::statuses::Status;
use crate::values::{Checkpoint, Job, Node, Operation};

pub const MOST_ATTEMPTS: usize = 2;
pub const MOST_ENDING_CHARS: usize = 400;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Yield {
    Concluded,
    Dropped,
    Returned,
    Nothing,
    Planned,
    Unplanned,
    Reviewed,
    Unreviewed,
    Silent,
}

pub const YIELDS: [Yield; 9] = [
    Yield::Concluded,
    Yield::Dropped,
    Yield::Returned,
    Yield::Nothing,
    Yield::Planned,
    Yield::Unplanned,
    Yield::Reviewed,
    Yield::Unreviewed,
    Yield::Silent,
];

pub const FRUITLESS: [Yield; 2] = [Yield::Nothing, Yield::Returned];

impl Yield {
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Concluded => "concluded",
            Self::Dropped => "dropped",
            Self::Returned => "returned",
            Self::Nothing => "nothing",
            Self::Planned => "planned",
            Self::Unplanned => "unplanned",
            Self::Reviewed => "reviewed",
            Self::Unreviewed => "unreviewed",
            Self::Silent => "silent",
        }
    }
}

#[must_use]
pub const fn of_task(task: &Node, held: bool) -> Yield {
    match (held, task.status) {
        (true, _) => Yield::Nothing,
        (false, Status::Done) => Yield::Concluded,
        (false, Status::Dropped) => Yield::Dropped,
        (false, _) => Yield::Returned,
    }
}

#[must_use]
pub const fn of_plan(added: usize) -> Yield {
    if added == 0 { Yield::Unplanned } else { Yield::Planned }
}

#[must_use]
pub const fn of_review(settled: usize) -> Yield {
    if settled == 0 {
        Yield::Unreviewed
    } else {
        Yield::Reviewed
    }
}

#[must_use]
pub const fn judges(operation: Operation) -> bool {
    matches!(operation, Operation::Verify | Operation::Retract)
}

#[must_use]
pub fn ending(how: &str) -> String {
    how.trim().chars().take(MOST_ENDING_CHARS).collect()
}

#[must_use]
pub fn fruitless(jobs: &[Job], task: &str) -> usize {
    jobs.iter()
        .filter(|job| job.node == task && FRUITLESS.iter().any(|yielded| job.result == yielded.name()))
        .count()
}

#[must_use]
pub fn unfinished(task: &str, jobs: &[Job], parts: &[Node], rounds: &[Job]) -> bool {
    let last = jobs
        .iter()
        .filter(|job| job.node == task && job.ended_at > 0)
        .max_by_key(|job| job.n);
    last.is_some_and(|job| {
        let fruitless = FRUITLESS.iter().any(|yielded| job.result == yielded.name());
        let split = parts.iter().any(|part| part.created_at >= job.ended_at);
        let seen = rounds.iter().any(|round| saw(round, job));
        fruitless && !split && !seen
    })
}

fn saw(round: &Job, run: &Job) -> bool {
    let planned = [Yield::Planned, Yield::Unplanned]
        .iter()
        .any(|yielded| round.result == yielded.name());
    let after = round.started_at > run.ended_at || (round.started_at == run.ended_at && round.n > run.n);
    round.ended_at > 0 && after && planned
}

#[must_use]
pub fn in_run(task: &str, jobs: &[Job], live: &[String]) -> bool {
    jobs.iter()
        .any(|job| job.node == task && job.ended_at == 0 && job.profile == WORK.name && live.contains(&job.name))
}

#[must_use]
pub fn told(checkpoints: &[Checkpoint]) -> Vec<&Checkpoint> {
    let mut kept: Vec<&Checkpoint> = checkpoints.iter().filter(|left| !left.late).collect();
    kept.sort_by_key(|left| left.seq);
    let from = kept.len().saturating_sub(MOST_ATTEMPTS);
    kept.split_off(from)
}

#[must_use]
pub const fn asks(fruitless: usize) -> bool {
    fruitless > 0 && fruitless.is_multiple_of(MOST_ATTEMPTS)
}
