use crate::ago::{lease, since};
use crate::audit::{Concern, Trouble};
use crate::ranking::Candidate;
use crate::render::agenda::{Blocked, resting, waits};
use crate::render::delta::recent;
use crate::render::lists::{DOT, cut, number, section};
use crate::render::next::{ranked, rest};
use crate::render::orient::Busy;
use crate::values::{Agent, EVERYONE, Lease, Node};

pub const MOST_STATUS: usize = 8;
pub const NEEDING: [Trouble; 6] = [
    Trouble::Stuck,
    Trouble::Unverified,
    Trouble::Contradicted,
    Trouble::Stale,
    Trouble::Settled,
    Trouble::Idle,
];
pub const NOBODY: &str = "none yet: an agent shows here after its first call";
pub const NOTHING_NEEDED: &str = "nothing: no questions to you, no findings to verify, no stale claims";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Worker {
    pub agent: Agent,
    pub claims: Vec<Busy>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Sent {
    pub hint: Node,
    pub delivered: Option<i64>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Overview {
    pub workers: Vec<Worker>,
    pub lease: Option<Lease>,
    pub ready: Vec<Candidate>,
    pub blocked: Vec<Blocked>,
    pub asked: Vec<Node>,
    pub concerns: Vec<Concern>,
    pub hints: Vec<Sent>,
    pub idle: Option<Lease>,
    pub idle_seconds: i64,
    pub delta: Option<Vec<String>>,
    pub now: i64,
}

#[must_use]
pub fn overview(view: &Overview) -> String {
    let sections = [
        Some(agents(view)),
        Some(planner(view)),
        Some(ready(view)),
        blocked(view),
        Some(needs(view)),
        hints(view),
        view.delta.as_deref().map(recent),
    ];
    sections.into_iter().flatten().collect()
}

fn agents(view: &Overview) -> String {
    let now = view.now;
    let (present, quiet): (Vec<&Worker>, Vec<&Worker>) = view
        .workers
        .iter()
        .partition(|worker| !worker.claims.is_empty() || now.saturating_sub(worker.agent.last_at) < view.idle_seconds);
    let (mut lines, mut free) = (Vec::new(), Vec::new());
    for worker in present {
        let (name, called) = (&worker.agent.name, since(worker.agent.last_at, now));
        if worker.claims.is_empty() {
            free.push(format!("{name}{DOT}no claim{DOT}last call {called}"));
        }
        for busy in &worker.claims {
            let task = &busy.task;
            let checkpoint = busy.checkpoint.map_or_else(
                || "no checkpoint".to_owned(),
                |at| format!("checkpoint {}", since(at, now)),
            );
            let left = task
                .claim
                .as_ref()
                .map_or_else(String::new, |claim| lease(claim.lease_until, now));
            lines.push(format!(
                "{name} on {} \"{}\"{DOT}{checkpoint}{DOT}{left}{DOT}last call {called}",
                task.id, task.title
            ));
        }
    }
    let mut rows = cut(&lines, MOST_STATUS, "hypha find --status claimed");
    let room = MOST_STATUS.saturating_sub(lines.len());
    rows.extend(free.iter().take(room).cloned());
    let hidden = free.len().saturating_sub(room);
    if hidden > 0 {
        rows.push(number(
            hidden,
            "more agent without a claim",
            "more agents without a claim",
        ));
    }
    if !quiet.is_empty() {
        rows.push(format!(
            "{} quiet for a day or more",
            number(quiet.len(), "more agent", "more agents")
        ));
    }
    if rows.is_empty() {
        rows.push(NOBODY.to_owned());
    }
    section("AGENTS", &rows)
}

fn planner(view: &Overview) -> String {
    let live = view.lease.as_ref().filter(|held| held.until > view.now);
    let text = match (live, &view.idle) {
        (Some(held), _) => format!("{} plans what comes next ({})", held.owner, lease(held.until, view.now)),
        (None, Some(held)) => format!(
            "idle since {}'s round, until new goals, questions, findings or hints",
            held.owner
        ),
        (None, None) => "nobody".to_owned(),
    };
    section("PLANNING", &[text])
}

fn ready(view: &Overview) -> String {
    if view.ready.is_empty() {
        let none = match &view.idle {
            Some(held) => resting(&held.owner),
            None => "none: an agent's hypha next --claim plans what comes next".to_owned(),
        };
        return section("READY", &[none]);
    }
    let lines: Vec<String> = view.ready.iter().map(|candidate| ranked(candidate, view.now)).collect();
    let mut rows = vec![format!("{}, best first", number(lines.len(), "task", "tasks"))];
    rows.extend(cut(&lines, MOST_STATUS, &rest(lines.len(), "")));
    section("READY", &rows)
}

fn blocked(view: &Overview) -> Option<String> {
    if view.blocked.is_empty() {
        return None;
    }
    let lines: Vec<String> = view.blocked.iter().map(waits).collect();
    Some(section(
        "BLOCKED",
        &cut(&lines, MOST_STATUS, "hypha find --kind task --status open"),
    ))
}

fn needs(view: &Overview) -> String {
    let mut lines: Vec<String> = view
        .asked
        .iter()
        .map(|question| {
            format!(
                "{} \"{}\" asked by {}: hypha add decision \"<answer>\" --link answers:{}",
                question.id, question.title, question.author, question.id
            )
        })
        .collect();
    lines.extend(
        view.concerns
            .iter()
            .filter(|concern| concern.asking && NEEDING.contains(&concern.trouble))
            .map(|concern| format!("{}: {}", concern.subject, concern.command)),
    );
    if lines.is_empty() {
        return section("NEEDS YOU", &[NOTHING_NEEDED.to_owned()]);
    }
    section("NEEDS YOU", &cut(&lines, MOST_STATUS, "hypha review"))
}

fn hints(view: &Overview) -> Option<String> {
    if view.hints.is_empty() {
        return None;
    }
    let lines: Vec<String> = view
        .hints
        .iter()
        .map(|sent| {
            let hint = &sent.hint;
            let state = match sent.delivered {
                _ if hint.recipient == EVERYONE => "every agent sees it in orient".to_owned(),
                Some(at) => format!("delivered {}", since(at, view.now)),
                None => "not yet".to_owned(),
            };
            format!("{} to {}: {state}", hint.id, hint.recipient)
        })
        .collect();
    Some(section("HINTS", &cut(&lines, MOST_STATUS, "hypha find --kind hint")))
}
