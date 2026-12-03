use crate::relations::Relation;
use crate::render::delta::MOST_DELTA;
use crate::render::line::{header, line};
use crate::render::lists::{cut, number, section};
use crate::render::orient::MOST_AREAS;
use crate::statuses::{Status, moved};
use crate::values::Node;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Outcome {
    pub done: String,
    pub node: Node,
    pub notes: Vec<String>,
    pub links: Vec<String>,
    pub effects: Vec<String>,
    pub similar: Vec<Node>,
    pub warnings: Vec<String>,
}

impl Outcome {
    #[must_use]
    pub fn new(done: &str, node: Node) -> Self {
        Self {
            done: done.to_owned(),
            node,
            notes: Vec::new(),
            links: Vec::new(),
            effects: Vec::new(),
            similar: Vec::new(),
            warnings: Vec::new(),
        }
    }
}

#[must_use]
pub fn outcome(outcome: &Outcome) -> String {
    let similar: Vec<String> = outcome.similar.iter().map(|node| line(node, &[])).collect();
    let warnings: Vec<String> = outcome.warnings.iter().map(|warning| format!("! {warning}")).collect();
    let parts = [
        format!("{} {}\n", outcome.done, header(&outcome.node)),
        plain(&outcome.notes),
        listed("linked", &outcome.links),
        listed("effects", &outcome.effects),
        listed("similar", &similar),
        plain(&warnings),
    ];
    parts.concat()
}

fn plain(lines: &[String]) -> String {
    lines.iter().flat_map(|line| [line.as_str(), "\n"]).collect()
}

fn listed(label: &str, lines: &[String]) -> String {
    if lines.is_empty() {
        return String::new();
    }
    section(label, lines)
}

#[must_use]
pub fn linked(relation: Relation, target: &str, label: &str) -> String {
    if label.is_empty() {
        format!("{relation} {target}")
    } else {
        format!("{relation} {target} ({label})")
    }
}

#[must_use]
pub fn claimed(task: &Node, from: bool, area: bool) -> Option<String> {
    let mut taken = Vec::new();
    if from {
        taken.push(format!("derived_from {}", task.id));
    }
    if area && !task.area.is_empty() {
        taken.push(format!("area {}", task.area));
    }
    if taken.is_empty() {
        return None;
    }
    Some(format!("from your claim {}: {}", task.id, taken.join(", ")))
}

#[must_use]
pub fn takes_place(successor: &str) -> String {
    format!("{successor} takes its place")
}

#[must_use]
pub fn superseded(old: &str, successor: &str) -> String {
    format!("{old} superseded by {successor}")
}

#[must_use]
pub fn was_superseded(old: &str, successor: &str) -> String {
    format!("{old} was superseded by {successor}")
}

#[must_use]
pub fn was_retracted(id: &str, reason: &str) -> String {
    format!("{id} was retracted: {reason}")
}

#[must_use]
pub fn marked(ids: &[String], cause: &str) -> Option<String> {
    if ids.is_empty() {
        return None;
    }
    let shown = cut(ids, MOST_DELTA, "hypha review");
    Some(format!("marked for review: {} ({cause})", shown.join(", ")))
}

#[must_use]
pub fn derives(target: &Node, successor: Option<&str>) -> String {
    match successor {
        Some(successor) => format!(
            "derives from {}, superseded by {successor}: derive from {successor} instead",
            target.id
        ),
        None => format!("derives from {}, which is {}", target.id, target.status),
    }
}

#[must_use]
pub fn flagged(source: &str, cause: &str) -> String {
    format!("{source} marked for review: {cause}")
}

#[must_use]
pub fn answered_by(source: &str) -> String {
    format!("{}: {source} answers it", moved(Status::Open, Status::Answered))
}

#[must_use]
pub fn answered(question: &str) -> String {
    format!("{question} answered")
}

#[must_use]
pub fn kept(question: &Node) -> String {
    format!("{} stays {}", question.id, question.status)
}

#[must_use]
pub fn unanswered() -> String {
    format!("{}: no answer left", moved(Status::Answered, Status::Open))
}

#[must_use]
pub fn reopened(question: &str) -> String {
    format!("{question} open again: no answer left")
}

#[must_use]
pub fn freed_from(task: &str, owner: &str) -> String {
    format!("freed {task} from {owner}")
}

#[must_use]
pub fn no_area(id: &str) -> String {
    format!("no area: hypha update {id} --area <area> puts it on the map")
}

#[must_use]
pub fn split(id: &str) -> String {
    format!("{id} waits on its parts now: hypha conclude --release hands it back, then hypha next --claim takes a part")
}

#[must_use]
pub fn no_goal(id: &str) -> String {
    format!("serves no goal: hypha update {id} --link part_of:<goal or task> puts it under one")
}

#[must_use]
pub fn two_tasks(id: &str, joiner: &str) -> String {
    format!(
        "may hold more than one task (\"{joiner}\"): if so, split it into parts with hypha add task \"<part>\" \
         --parent {id} --criterion \"<how to tell>\""
    )
}

#[must_use]
pub fn new_area(id: &str, area: &str, others: &[String]) -> String {
    let mut shown: Vec<String> = others.iter().take(MOST_AREAS).cloned().collect();
    let hidden = others.len().saturating_sub(MOST_AREAS);
    if hidden > 0 {
        shown.push(number(hidden, "more area", "more areas"));
    }
    format!(
        "new area {area}, beside {}: if you meant one of those, hypha update {id} --area <area>",
        shown.join(", ")
    )
}
