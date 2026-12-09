use core::cmp::Reverse;
use core::slice;
use std::collections::BTreeMap;

use crate::ago::{lease, since};
use crate::audit::Concern;
use crate::health::{Observation, concerns, dotted};
use crate::kinds::Kind;
use crate::ranking::Candidate;
use crate::render::agenda::{ASK_FOR_GOAL, resting};
use crate::render::delta::{quoted, recent};
use crate::render::lists::{BAR, DOT, brief, cut, more, number, section, tally};
use crate::render::next::{PARTED, parted, ranked, rest};
use crate::render::review::attention;
use crate::render::show::notes;
use crate::summaries::lag;
use crate::values::{Checkpoint, HUMAN, Lease, Node};

pub const MOST_CLAIMS: usize = 3;
pub const MOST_ASKED: usize = 3;
pub const MOST_HINTS: usize = 3;
pub const MOST_GOALS: usize = 3;
pub const MOST_OTHERS: usize = 5;
pub const MOST_READY: usize = 5;
pub const MOST_AREAS: usize = 12;
pub const NO_GOAL: &str = "none open: hypha add goal \"<what success means>\" --criterion \"<how to tell>\"";
pub const NOTHING_READY: &str = "none: hypha next --claim plans what comes next";
pub const UNNAMED: &str = "set HYPHA_AGENT=<name> to give this agent a name that lasts";
pub const UNNAMED_HUMAN: &str =
    "HYPHA_AGENT not set: an agent sets HYPHA_AGENT=<its name>; you set HYPHA_AGENT=human to claim";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Holding {
    pub task: Node,
    pub checkpoint: Option<Checkpoint>,
    pub recorded: Vec<Node>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Progress {
    pub goal: Node,
    pub tasks: Vec<Node>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Busy {
    pub task: Node,
    pub checkpoint: Option<i64>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Orientation {
    pub project: String,
    pub actor: String,
    pub named: bool,
    pub holdings: Vec<Holding>,
    pub asked: Vec<Node>,
    pub hints: Vec<Node>,
    pub goals: Vec<Progress>,
    pub delta: Option<Vec<String>>,
    pub others: Vec<Busy>,
    pub ready: Vec<Candidate>,
    pub concerns: Vec<Concern>,
    pub nodes: Vec<Node>,
    pub observation: Observation,
    pub idle: Option<Lease>,
    pub session: u64,
    pub now: i64,
}

#[must_use]
pub fn orientation(view: &Orientation) -> String {
    let sections = [
        Some(section("PROJECT", slice::from_ref(&view.project))),
        Some(you(view)),
        hints(view),
        Some(goals(view)),
        view.delta.as_deref().map(recent),
        others(view),
        Some(ready(view)),
        attention(&view.concerns),
        map(view),
        Some(store(&view.observation)),
    ];
    sections.into_iter().flatten().collect()
}

#[must_use]
pub fn store(observation: &Observation) -> String {
    let mut lines = vec![format!("{} (SQLite {})", observation.store, dotted(observation.sqlite))];
    lines.extend(concerns(observation).into_iter().map(|concern| format!("! {concern}")));
    section("STORE", &lines)
}

fn you(view: &Orientation) -> String {
    let actor = &view.actor;
    let who = match (view.named, view.session) {
        (true, _) => format!("agent {actor}"),
        (false, 0) => format!("{actor}, {UNNAMED_HUMAN}"),
        (false, _) => format!("unnamed, acting as {actor}: {UNNAMED}"),
    };
    let mut lines = vec![who];
    for holding in view.holdings.iter().take(MOST_CLAIMS) {
        lines.extend(held(holding, view.session, view.now));
    }
    let hidden = view.holdings.len().saturating_sub(MOST_CLAIMS);
    if hidden > 0 {
        lines.push(more(hidden, &format!("hypha find --owner {actor} --status claimed")));
    }
    let asked: Vec<String> = view
        .asked
        .iter()
        .map(|question| format!("asked of you: {} \"{}\"", question.id, question.title))
        .collect();
    let call = format!("hypha find --kind question --status open --to {actor}");
    lines.extend(cut(&asked, MOST_ASKED, &call));
    section("YOU", &lines)
}

fn held(holding: &Holding, session: u64, now: i64) -> Vec<String> {
    let task = &holding.task;
    let mut parts = vec![format!("holding {} \"{}\"", task.id, task.title)];
    if let Some(claim) = &task.claim {
        parts.push(format!("claimed {}", since(claim.taken_at, now)));
        parts.push(lease(claim.lease_until, now));
    }
    parts.push(format!("fence {}", task.fence));
    if parted(task, session) {
        parts.push(format!(
            "{PARTED}: if it is gone, hypha next --task {} takes it over",
            task.id
        ));
    }
    let mut lines = vec![parts.join(DOT)];
    if let Some(checkpoint) = &holding.checkpoint {
        lines.push(checkpointed(checkpoint, now));
    }
    if !holding.recorded.is_empty() {
        let kinds: Vec<Kind> = holding.recorded.iter().map(|node| node.kind).collect();
        lines.push(format!(
            "recorded during {}: {} (hypha show {})",
            task.id,
            tally(&kinds),
            task.id
        ));
    }
    lines
}

fn checkpointed(checkpoint: &Checkpoint, now: i64) -> String {
    let mut parts = vec![format!("last checkpoint {}", since(checkpoint.at, now))];
    let call = format!("hypha show {}", checkpoint.task);
    for (label, text) in notes(checkpoint) {
        if !text.is_empty() {
            parts.push(format!("{label}: {}", brief(text, &call)));
        }
    }
    parts.join(DOT)
}

fn hints(view: &Orientation) -> Option<String> {
    if view.hints.is_empty() {
        return None;
    }
    let items: Vec<String> = newest(&view.hints)
        .iter()
        .map(|hint| format!("{} from {}: {}", hint.id, hint.author, quoted(hint)))
        .collect();
    let kept = cut(&items, MOST_HINTS, "hypha find --kind hint --status active");
    Some(section("HINTS", &[kept.join(BAR)]))
}

#[must_use]
pub fn listed<'a>(hints: &'a [Node], actor: &str) -> Vec<&'a Node> {
    newest(hints)
        .into_iter()
        .take(MOST_HINTS)
        .filter(|hint| hint.recipient == actor)
        .collect()
}

fn newest(hints: &[Node]) -> Vec<&Node> {
    let mut hints: Vec<&Node> = hints.iter().collect();
    hints.sort_by_key(|hint| Reverse(hint.created_seq));
    hints
}

fn goals(view: &Orientation) -> String {
    if view.goals.is_empty() {
        let none = if view.actor == HUMAN {
            NO_GOAL.to_owned()
        } else {
            format!("none open: {ASK_FOR_GOAL}")
        };
        return section("GOAL", &[none]);
    }
    let mut goals: Vec<&Progress> = view.goals.iter().collect();
    goals.sort_by_key(|progress| (progress.goal.priority, progress.goal.created_seq));
    let lines: Vec<String> = goals.into_iter().map(aimed).collect();
    section("GOAL", &cut(&lines, MOST_GOALS, "hypha find --kind goal --status open"))
}

fn aimed(progress: &Progress) -> String {
    let goal = &progress.goal;
    let mut parts = vec![format!("{} {} \"{}\"", goal.id, goal.status, goal.title)];
    if !goal.criterion.is_empty() {
        parts.push(format!(
            "when: {}",
            brief(&goal.criterion, &format!("hypha show {}", goal.id))
        ));
    }
    let settled = progress.tasks.iter().filter(|task| task.status.settled()).count();
    if progress.tasks.is_empty() {
        parts.push(format!(
            "no tasks yet: hypha add task \"<title>\" --parent {} --criterion \"<how to tell>\"",
            goal.id
        ));
    } else {
        parts.push(format!("{settled} of {} tasks settled", progress.tasks.len()));
    }
    parts.join(DOT)
}

fn others(view: &Orientation) -> Option<String> {
    if view.others.is_empty() {
        return None;
    }
    let items: Vec<String> = view.others.iter().map(|busy| working(busy, view.now)).collect();
    let kept = cut(&items, MOST_OTHERS, "hypha find --status claimed");
    Some(section("OTHERS", &[kept.join(BAR)]))
}

fn working(busy: &Busy, now: i64) -> String {
    let task = &busy.task;
    let (owner, taken) = task
        .claim
        .as_ref()
        .map_or(("", 0), |claim| (claim.owner.as_str(), claim.taken_at));
    let mut head = format!("{owner} on {}", task.id);
    if !task.area.is_empty() {
        head = format!("{head} {}", task.area);
    }
    let activity = match busy.checkpoint {
        Some(at) => format!("checkpoint {}", since(at, now)),
        None => format!("claimed {}", since(taken, now)),
    };
    format!("{head}{DOT}{activity}")
}

fn ready(view: &Orientation) -> String {
    if view.ready.is_empty() {
        let none = match &view.idle {
            Some(held) => resting(&held.owner, view.actor == HUMAN),
            None => NOTHING_READY.to_owned(),
        };
        return section("READY", &[none]);
    }
    let items: Vec<String> = view.ready.iter().map(|candidate| ranked(candidate, view.now)).collect();
    section("READY", &[cut(&items, MOST_READY, &rest(items.len(), "")).join(BAR)])
}

fn map(view: &Orientation) -> Option<String> {
    let mut sizes: BTreeMap<String, usize> = BTreeMap::new();
    for node in &view.nodes {
        let mut path = String::new();
        for part in node.area.split('/').filter(|part| !part.is_empty()) {
            if !path.is_empty() {
                path.push('/');
            }
            path.push_str(part);
            *sizes.entry(path.clone()).or_default() += 1;
        }
    }
    if sizes.is_empty() {
        return None;
    }
    let mut largest: Vec<(&str, usize)> = sizes.iter().map(|(area, size)| (area.as_str(), *size)).collect();
    largest.sort_by_key(|&(area, size)| (Reverse(size), area));
    let hidden = largest.len().saturating_sub(MOST_AREAS);
    largest.truncate(MOST_AREAS);
    largest.sort_unstable();
    let mut items: Vec<String> = largest
        .into_iter()
        .map(|(area, size)| region(view, area, size))
        .collect();
    if hidden > 0 {
        items.push(number(hidden, "more area", "more areas"));
    }
    Some(section("MAP", &[items.join(DOT)]))
}

fn region(view: &Orientation, area: &str, size: usize) -> String {
    match lag(&view.nodes, area) {
        (Some(summary), behind) => format!("{area} {size} {} ({behind} behind)", summary.id),
        (None, _) => format!("{area} {size}"),
    }
}
