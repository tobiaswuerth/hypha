use crate::answers::{Code, Failure};
use crate::fields::{MOST_TITLE_CHARS, title};
use crate::kinds::Kind;
use crate::render::jobs::leftovers;
use crate::values::{Checkpoint, Node};
use crate::work::Ending;

pub const MOST_OBSTACLES: usize = 2;

#[must_use]
pub const fn exhausted(depth: usize, made: usize) -> bool {
    depth + made >= MOST_OBSTACLES
}

#[must_use]
pub fn clearing(task: &Node, told: &[&Checkpoint]) -> Node {
    let id = task.id.as_str();
    let title: String = format!("Clear the way for {id}: {}", task.title)
        .chars()
        .take(MOST_TITLE_CHARS)
        .collect();
    Node {
        criterion: format!("{id} can go on: what kept its last runs from a result is resolved or worked around"),
        body: format!(
            "No run finished {id}. What the last runs left:\n{}Plan what clears the way for {id}, or tasks that reach \
             its goal another way and then drop {id}; {id} is ready again once this goal is met or dropped.",
            leftovers(told)
        ),
        area: task.area.clone(),
        priority: task.priority,
        ..Node::new("", Kind::Goal, &title)
    }
}

pub fn blockable(ending: Ending, blocked: bool) -> Result<(), Failure> {
    if !blocked || ending == Ending::Released {
        return Ok(());
    }
    Err(Failure::new(
        Code::Argument,
        "--blocked hands the task back: add --release, or leave --blocked out when the task is finished".to_owned(),
    ))
}

pub fn obstacle(task: &Node, must: &str) -> Result<Node, Failure> {
    let must = title(must).map_err(|_| {
        Failure::new(
            Code::Argument,
            format!(
                "--blocked is one line of 1 to {MOST_TITLE_CHARS} characters that says what must hold before the task \
                 can go on: shorten it, and put the rest in --remaining"
            ),
        )
    })?;
    Ok(Node {
        criterion: must.clone(),
        body: format!("Clears the way for {} \"{}\", which waits on it.", task.id, task.title),
        area: task.area.clone(),
        priority: task.priority,
        ..Node::new("", Kind::Goal, &must)
    })
}

#[must_use]
pub fn obstructed(task: &str, goal: &Node) -> String {
    format!(
        "{task} waits on {} \"{}\" now: a planner plans it, and {task} is ready again once it is met\n",
        goal.id, goal.title
    )
}
