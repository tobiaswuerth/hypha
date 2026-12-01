use crate::ago::lease;
use crate::ranking::{Candidate, reasons};
use crate::render::lists::{DOT, cut, number};
use crate::render::orient::MOST_READY;
use crate::values::Node;
use crate::work::elsewhere;

pub const MOST_NEXT: usize = 10;
pub const NARROW: &str = "hypha find --kind task --status open, or hypha next --area <area> to narrow";
pub const CLAIM_ONE: &str = "claim the first with hypha next --claim, or one of them with hypha next --task <id>";
pub const PARTED: &str = "in another process acting as you";
const SECOND: &str = "or pass --task <id> to take a second";

#[must_use]
pub fn counted(count: Option<i64>) -> usize {
    count.map_or(MOST_READY, |count| {
        usize::try_from(count).unwrap_or_default().clamp(1, MOST_NEXT)
    })
}

#[must_use]
pub fn ranked(candidate: &Candidate, now: i64) -> String {
    let task = &candidate.task;
    format!("{} {} \"{}\"", task.id, reasons(candidate, now), task.title)
}

#[must_use]
pub fn rest(total: usize, area: &str) -> String {
    if total > MOST_NEXT {
        return NARROW.to_owned();
    }
    if area.is_empty() {
        return format!("hypha next --count {total}");
    }
    format!("hypha next --area {area} --count {total}")
}

#[must_use]
pub fn listing(ready: &[Candidate], area: &str, count: usize, now: i64) -> String {
    let lines: Vec<String> = ready.iter().map(|candidate| ranked(candidate, now)).collect();
    let mut rows = vec![format!("ready: {}, best first", number(ready.len(), "task", "tasks"))];
    rows.extend(cut(&lines, count, &rest(ready.len(), area)));
    rows.push(CLAIM_ONE.to_owned());
    rows.join("\n") + "\n"
}

#[must_use]
pub fn outside(area: &str, ready: usize) -> String {
    format!(
        "no task ready in area {area}; {} ready elsewhere: hypha next lists them\n",
        number(ready, "task", "tasks")
    )
}

#[must_use]
pub fn taken(task: &Node, from: Option<&str>) -> String {
    let (id, fence) = (task.id.as_str(), task.fence);
    match from {
        Some(owner) => format!("claimed {id} with fence {fence}, taken over from {owner}\n"),
        None => format!("claimed {id} with fence {fence}\n"),
    }
}

#[must_use]
pub fn kept(task: &Node) -> String {
    format!("you hold {} already, with fence {}\n", task.id, task.fence)
}

#[must_use]
pub fn parted(task: &Node, session: u64) -> bool {
    task.claim.as_ref().is_some_and(|claim| elsewhere(claim, session))
}

#[must_use]
pub fn holding(claims: &[Node], session: u64, now: i64) -> String {
    let mut lines: Vec<String> = claims
        .iter()
        .map(|task| {
            let left = task
                .claim
                .as_ref()
                .map_or_else(String::new, |claim| format!("{DOT}{}", lease(claim.lease_until, now)));
            let apart = if parted(task, session) {
                format!("{DOT}{PARTED}")
            } else {
                String::new()
            };
            format!(
                "you hold {} \"{}\"{left}{DOT}fence {}{apart}",
                task.id, task.title, task.fence
            )
        })
        .collect();
    lines.extend(claims.first().map(|first| first_of(first, session)));
    lines.join("\n") + "\n"
}

fn first_of(task: &Node, session: u64) -> String {
    let id = task.id.as_str();
    if parted(task, session) {
        return format!(
            "{id} is held by another process acting as you: if it is gone, take it over with hypha next --task {id}, \
             {SECOND}"
        );
    }
    format!("conclude or release {id} first with hypha conclude, {SECOND}")
}
