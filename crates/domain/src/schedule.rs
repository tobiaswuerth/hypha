use std::collections::BTreeMap;

use crate::ago::lease;
use crate::planning::Turn;
use crate::policy::Policy;
use crate::states::TaskState;
use crate::tidy::{crowded, messy};

pub const AGENT: &str = "a";
pub const WORK: &str = "work";
pub const AFTER: &str = "--";
pub const MOST_HELD: usize = 3;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Limits {
    pub workers: usize,
    pub runs: usize,
    pub policy: Policy,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Picture {
    pub live: Vec<String>,
    pub ready: usize,
    pub plannable: bool,
    pub reviewable: bool,
    pub spent: usize,
    pub jobs: usize,
    pub open: usize,
    pub silent: usize,
    pub messy: usize,
    pub lag: usize,
    pub tidying: bool,
}

impl Picture {
    #[must_use]
    pub fn quiet(&self) -> bool {
        self.ready == 0 && !self.plannable && !self.reviewable && self.live.is_empty()
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Tick {
    Start(Vec<String>),
    Rest,
    Still(usize),
    Paused,
    Silenced,
}

#[must_use]
pub fn names(picture: &Picture, count: usize) -> Vec<String> {
    (picture.jobs + 1..)
        .map(|number| format!("{AGENT}{number}"))
        .filter(|name| !picture.live.contains(name))
        .take(count)
        .collect()
}

#[must_use]
pub fn schedule(picture: &Picture, limits: &Limits) -> Tick {
    if picture.silent >= limits.policy.silent {
        return Tick::Silenced;
    }
    let tidying = (picture.quiet() && messy(picture.messy, limits.policy.tidy_at))
        || (!picture.tidying && crowded(picture.messy, picture.lag, &limits.policy));
    let demand =
        picture.ready + usize::from(picture.plannable) + usize::from(picture.reviewable) + usize::from(tidying);
    let left = limits.runs.saturating_sub(picture.spent);
    if demand > 0 && left == 0 {
        return Tick::Paused;
    }
    let free = limits.workers.saturating_sub(picture.live.len());
    let fresh = names(picture, free.min(demand).min(left));
    if demand == 0 && picture.live.is_empty() {
        return Tick::Still(picture.open);
    }
    if fresh.is_empty() {
        return Tick::Rest;
    }
    Tick::Start(fresh)
}

#[must_use]
pub fn worker(hypha: &str, name: &str) -> Vec<String> {
    [hypha, WORK, name].map(str::to_owned).to_vec()
}

#[must_use]
pub fn started(names: &[String]) -> String {
    format!("started {}", names.join(", "))
}

#[must_use]
pub fn paused(limits: &Limits) -> String {
    format!(
        "paused after {} runs, with work left: press Start in the view, or run hypha drive --start, for {} more",
        limits.runs, limits.runs
    )
}

#[must_use]
pub fn silenced(silent: usize) -> String {
    format!(
        "stopped: the last {silent} runs ended without one call to Hypha, so their agents did not get their brief \
         or could not reach Hypha. Read a run's trace in the view, fix the command (it passes the brief best as \
         {{brief}}), then press Start"
    )
}

#[must_use]
pub fn unstarted(name: &str, error: &str) -> String {
    format!("{name} did not start: {error}")
}

#[must_use]
pub fn still(open: usize, holding: &[String]) -> String {
    if open == 0 {
        return "no goal is open: add the next one in the view, or with hypha add goal".to_owned();
    }
    if holding.is_empty() {
        return "waits, though nothing holds the open goals: that is a fault of Hypha, not of your project. Report it \
                with the output of hypha status"
            .to_owned();
    }
    format!(
        "waits for you: {}. Answer what the view lists under Needs you, give a hint, or press Start to plan anew",
        holding.join(", ")
    )
}

pub type QuietRuns = BTreeMap<String, i64>;

fn held_by(name: &str, quiet: &QuietRuns) -> String {
    quiet.get(name).map_or_else(
        || format!("held by {name}"),
        |seconds| format!("held by {name}, whose run went quiet: free again in about {seconds} s"),
    )
}

#[must_use]
pub fn holds(id: &str, state: &TaskState, quiet: &QuietRuns) -> Option<String> {
    match state {
        TaskState::Running(name) => Some(format!("{id} is {}", held_by(name, quiet))),
        TaskState::Waits(ids) => Some(format!("{id} waits on {}", ids.join(" and "))),
        TaskState::Deadlocked(ids) => Some(format!("{id} is deadlocked with {}", ids.join(" and "))),
        TaskState::Stuck(runs) => Some(format!(
            "{id} is stuck after {runs} runs without a result: a planner splits, changes or drops it, or you do"
        )),
        TaskState::Planning => Some(format!("{id} waits for a planner to split it")),
        TaskState::Moot => Some(format!("{id} is moot")),
        TaskState::Later => Some(format!("{id} is later")),
        TaskState::Ready | TaskState::Review(_) | TaskState::Done | TaskState::Dropped => None,
    }
}

#[must_use]
pub fn planning_hold(turn: &Turn, now: i64, quiet: &QuietRuns) -> Option<String> {
    match turn {
        Turn::Busy(held) if quiet.contains_key(&held.owner) => {
            Some(format!("planning is {}", held_by(&held.owner, quiet)))
        }
        Turn::Busy(held) => Some(format!(
            "planning is held by {} ({})",
            held.owner,
            lease(held.until, now)
        )),
        Turn::Idle(_) => Some("planning has nothing new since its last round".to_owned()),
        Turn::Plan(_) => None,
    }
}

#[must_use]
pub fn holding(tasks: Vec<String>, planning: Option<String>) -> Vec<String> {
    let more = tasks.len().saturating_sub(MOST_HELD);
    let mut lines: Vec<String> = tasks.into_iter().take(MOST_HELD).collect();
    if more > 0 {
        lines.push(format!("and {more} more"));
    }
    lines.extend(planning);
    lines
}

#[must_use]
pub fn failed(step: &str, error: &str) -> String {
    format!("{step} failed: {error}")
}
