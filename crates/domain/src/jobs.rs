use crate::profiles::{DECIDE, REVIEW, TIDY, WORK};
use crate::statuses::Status;
use crate::values::{Checkpoint, Job, Node, Operation};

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
    Tidied,
    Untidied,
    Decided,
    Left,
    Lost,
}

pub const YIELDS: [Yield; 14] = [
    Yield::Concluded,
    Yield::Dropped,
    Yield::Returned,
    Yield::Nothing,
    Yield::Planned,
    Yield::Unplanned,
    Yield::Reviewed,
    Yield::Unreviewed,
    Yield::Silent,
    Yield::Tidied,
    Yield::Untidied,
    Yield::Decided,
    Yield::Left,
    Yield::Lost,
];

pub const FRUITLESS: [Yield; 2] = [Yield::Nothing, Yield::Returned];

#[must_use]
pub fn yields_of(role: &str) -> &'static [Yield] {
    match role {
        name if name == WORK.name => &[
            Yield::Concluded,
            Yield::Dropped,
            Yield::Returned,
            Yield::Nothing,
            Yield::Silent,
            Yield::Lost,
        ],
        name if name == REVIEW.name => &[Yield::Reviewed, Yield::Unreviewed, Yield::Silent, Yield::Lost],
        name if name == TIDY.name => &[Yield::Tidied, Yield::Untidied, Yield::Silent, Yield::Lost],
        name if name == DECIDE.name => &[Yield::Decided, Yield::Left, Yield::Silent, Yield::Lost],
        _ => &[Yield::Planned, Yield::Unplanned, Yield::Silent, Yield::Lost],
    }
}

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
            Self::Tidied => "tidied",
            Self::Untidied => "untidied",
            Self::Decided => "decided",
            Self::Left => "left",
            Self::Lost => "lost",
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
pub const fn of_tidy(retired: usize) -> Yield {
    if retired == 0 { Yield::Untidied } else { Yield::Tidied }
}

#[must_use]
pub const fn of_decision(answered: bool) -> Yield {
    if answered { Yield::Decided } else { Yield::Left }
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
        let split = parts.iter().any(|part| part.created_seq > job.ended_seq);
        let seen = rounds.iter().any(|round| saw(round, job));
        fruitless && !split && !seen
    })
}

fn saw(round: &Job, run: &Job) -> bool {
    let planned = [Yield::Planned, Yield::Unplanned]
        .iter()
        .any(|yielded| round.result == yielded.name());
    round.ended_at > 0 && round.n > run.ended_n && planned
}

#[must_use]
pub fn reviews(finding: &Node, jobs: &[Job]) -> usize {
    jobs.iter()
        .filter(|job| job.profile == REVIEW.name && job.started_seq >= finding.created_seq && finished(job))
        .count()
}

#[must_use]
pub fn awaits_review(finding: &Node, jobs: &[Job], live: &[String], most: usize) -> bool {
    let reviewing = jobs.iter().any(|job| job.profile == REVIEW.name && running(job, live));
    !reviewing && reviews(finding, jobs) < most
}

#[must_use]
pub fn run_of<'a>(task: &str, jobs: &'a [Job], live: &[String]) -> Option<&'a str> {
    jobs.iter()
        .find(|job| job.node == task && job.profile == WORK.name && running(job, live))
        .map(|job| job.name.as_str())
}

#[must_use]
pub fn finished(job: &Job) -> bool {
    job.ended_at > 0 && job.result != Yield::Lost.name()
}

#[must_use]
pub fn running(job: &Job, live: &[String]) -> bool {
    job.ended_at == 0 && live.contains(&job.name)
}

#[must_use]
pub fn told(checkpoints: &[Checkpoint], attempts: usize) -> Vec<&Checkpoint> {
    let mut kept: Vec<&Checkpoint> = checkpoints.iter().filter(|left| !left.late).collect();
    kept.sort_by_key(|left| left.seq);
    let from = kept.len().saturating_sub(attempts);
    kept.split_off(from)
}

#[must_use]
pub const fn asks(fruitless: usize, attempts: usize) -> bool {
    fruitless > 0 && fruitless.is_multiple_of(attempts)
}
