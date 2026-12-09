use crate::answers::{Code, Failure};
use crate::fields::{MOST_TITLE_CHARS, title};
use crate::kinds::Kind;
use crate::places::closed;
use crate::values::Node;
use crate::work::Ending;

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

pub fn served(task: &Node, chain: &[Node]) -> Result<(), Failure> {
    let Some(goal) = closed(chain) else {
        return Ok(());
    };
    Err(Failure::new(
        Code::Refused,
        format!(
            "{} serves {}, which is {}: hand it back without --blocked",
            task.id, goal.id, goal.status
        ),
    ))
}

#[must_use]
pub fn wholes(task: &Node, aims: &[Node]) -> Vec<String> {
    if aims.is_empty() {
        return vec![task.id.clone()];
    }
    aims.iter().map(|aim| aim.id.clone()).collect()
}
