use crate::ranking::live;
use crate::statuses::Status;
use crate::values::Node;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TaskState {
    Ready,
    Running(String),
    Waits(Vec<String>),
    Deadlocked(Vec<String>),
    Planning,
    Stuck(String),
    Moot,
    Later,
    Review(usize),
    Done,
    Dropped,
}

impl TaskState {
    #[must_use]
    pub const fn name(&self) -> &'static str {
        match self {
            Self::Ready => "ready",
            Self::Running(_) => "running",
            Self::Waits(_) => "waits",
            Self::Deadlocked(_) => "deadlocked",
            Self::Planning => "planning",
            Self::Stuck(_) => "stuck",
            Self::Moot => "moot",
            Self::Later => "later",
            Self::Review(_) => "review",
            Self::Done => "done",
            Self::Dropped => "dropped",
        }
    }
}

#[derive(Debug, Clone, Copy, Default)]
pub struct Facts<'a> {
    pub blockers: &'a [Node],
    pub reaching: &'a [String],
    pub circle: &'a [String],
    pub run: Option<&'a str>,
    pub moot: bool,
    pub parked: bool,
    pub unfinished: bool,
    pub findings: usize,
}

#[must_use]
pub fn state(task: &Node, facts: &Facts<'_>, now: i64) -> TaskState {
    match task.status {
        Status::Done if facts.findings > 0 => TaskState::Review(facts.findings),
        Status::Done => TaskState::Done,
        Status::Dropped => TaskState::Dropped,
        Status::Later => TaskState::Later,
        _ => unsettled(task, facts, now),
    }
}

fn unsettled(task: &Node, facts: &Facts<'_>, now: i64) -> TaskState {
    let owner = task
        .claim
        .as_ref()
        .filter(|claim| task.status == Status::Claimed && live(claim, now))
        .map(|claim| claim.owner.as_str());
    if let Some(name) = owner.or(facts.run) {
        return TaskState::Running(name.to_owned());
    }
    if facts.parked {
        return TaskState::Later;
    }
    if facts.moot {
        return TaskState::Moot;
    }
    if !facts.circle.is_empty() {
        return TaskState::Deadlocked(facts.circle.to_vec());
    }
    let waiting: Vec<&Node> = facts
        .blockers
        .iter()
        .filter(|blocker| !blocker.status.settled())
        .collect();
    let question = waiting.iter().find(|blocker| facts.reaching.contains(&blocker.id));
    if let Some(asked) = question {
        return TaskState::Stuck(asked.id.clone());
    }
    if !waiting.is_empty() {
        return TaskState::Waits(waiting.iter().map(|blocker| blocker.id.clone()).collect());
    }
    if facts.unfinished {
        TaskState::Planning
    } else {
        TaskState::Ready
    }
}
