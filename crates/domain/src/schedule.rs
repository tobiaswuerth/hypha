use std::collections::BTreeSet;

use crate::kinds::Kind;
use crate::planning::{GIVE_BACK, Turn};
use crate::policy::Policy;
use crate::render::runs::{LOST_AFTER_SECONDS, RUN_SECONDS};
use crate::states::TaskState;
use crate::tidy::{crowded, messy};
use crate::values::HUMAN;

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

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Planning {
    Due,
    Welcome,
    Not,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Picture {
    pub live: Vec<String>,
    pub ready: usize,
    pub planning: Planning,
    pub reviews: usize,
    pub spent: usize,
    pub jobs: usize,
    pub open: usize,
    pub silent: usize,
    pub messy: usize,
    pub lag: usize,
    pub overview: bool,
    pub tidying: bool,
    pub unheard: usize,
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
    let free = limits.workers.saturating_sub(picture.live.len());
    let firm = picture.ready + picture.reviews;
    let planning = match picture.planning {
        Planning::Due => true,
        Planning::Welcome => free > firm,
        Planning::Not => false,
    };
    let wanted = firm + usize::from(planning);
    let spare = free > wanted && messy(picture.messy, limits.policy.tidy_at);
    let tidying =
        !picture.tidying && (picture.overview || spare || crowded(picture.messy, picture.lag, &limits.policy));
    let demand = wanted + usize::from(tidying);
    let left = limits.runs.saturating_sub(picture.spent);
    if demand > 0 && left == 0 {
        return Tick::Paused;
    }
    let trial = limits
        .policy
        .silent
        .saturating_sub(picture.silent.saturating_add(picture.unheard));
    let fresh = names(picture, free.min(demand).min(left).min(trial));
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

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Hold {
    pub said: String,
    pub passing: bool,
}

#[must_use]
pub fn still(open: usize, holding: &[Hold]) -> String {
    if open == 0 {
        return "no goal is open: add the next one in the view, or with hypha add goal".to_owned();
    }
    if holding.is_empty() {
        return "waits, though nothing holds the open goals: that is a fault of Hypha, not of your project. Report it with \
             the output of hypha status"
            .to_owned();
    }
    let said: Vec<&str> = holding.iter().map(|hold| hold.said.as_str()).collect();
    if holding.iter().all(|hold| hold.passing) {
        return format!(
            "waits on work in progress, with nothing for you to do: {}",
            said.join(", ")
        );
    }
    format!(
        "waits for you: {}. Answer what the view lists under Needs you, give a hint, or press Start to plan anew",
        said.join(", ")
    )
}

pub type QuietRuns = BTreeSet<String>;

fn held_by(name: &str, quiet: &QuietRuns) -> String {
    if quiet.contains(name) {
        let back = RUN_SECONDS + LOST_AFTER_SECONDS;
        format!("held by {name}, whose run went quiet: Hypha takes it back about {back} s after its last beat")
    } else {
        format!("held by {name}")
    }
}

fn passing(said: String) -> Hold {
    Hold { said, passing: true }
}

fn yours(said: String) -> Hold {
    Hold { said, passing: false }
}

#[must_use]
pub fn holds(id: &str, state: &TaskState, quiet: &QuietRuns) -> Option<Hold> {
    match state {
        TaskState::Running(name) => Some(passing(format!("{id} is {}", held_by(name, quiet)))),
        TaskState::Waits(ids) => {
            let said = format!("{id} waits on {}", ids.join(" and "));
            let asked = ids.iter().any(|waited| Kind::of_id(waited) == Some(Kind::Question));
            Some(if asked { yours(said) } else { passing(said) })
        }
        TaskState::Deadlocked(ids) => Some(yours(format!("{id} is deadlocked with {}", ids.join(" and ")))),
        TaskState::Stuck(runs) => Some(yours(format!(
            "{id} is stuck after {runs} runs without a result: a planner splits, changes or drops it, or you do"
        ))),
        TaskState::Planning => Some(yours(format!("{id} waits for a planner to split it"))),
        TaskState::Moot => Some(yours(format!("{id} is moot"))),
        TaskState::Later => Some(yours(format!("{id} is later"))),
        TaskState::Ready | TaskState::Review(_) | TaskState::Done | TaskState::Dropped => None,
    }
}

#[must_use]
pub fn planning_hold(turn: &Turn, quiet: &QuietRuns) -> Option<Hold> {
    match turn {
        Turn::Busy(held) if held.owner == HUMAN => Some(yours(format!(
            "planning is held by {HUMAN}, who plans by hand: {GIVE_BACK}"
        ))),
        Turn::Busy(held) => Some(passing(format!("planning is {}", held_by(&held.owner, quiet)))),
        Turn::Idle(_) => Some(yours("planning has nothing new since its last round".to_owned())),
        Turn::Plan(_) => None,
    }
}

#[must_use]
pub fn holding(mut tasks: Vec<Hold>, planning: Option<Hold>) -> Vec<Hold> {
    let hidden = tasks.split_off(MOST_HELD.min(tasks.len()));
    if !hidden.is_empty() {
        tasks.push(Hold {
            said: format!("and {} more", hidden.len()),
            passing: hidden.iter().all(|hold| hold.passing),
        });
    }
    tasks.extend(planning);
    tasks
}

#[must_use]
pub fn failed(step: &str, error: &str) -> String {
    format!("{step} failed: {error}")
}
