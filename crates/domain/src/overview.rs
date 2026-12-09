use std::collections::BTreeSet;

use crate::answers::{Code, Failure};
use crate::kinds::Kind;
use crate::render::lists::number;
use crate::statuses::Status;
use crate::values::{HUMAN, Node};

#[must_use]
pub const fn due(every: usize, runs: usize) -> bool {
    every > 0 && runs >= every
}

#[must_use]
pub fn of_project(node: &Node) -> bool {
    node.kind == Kind::Summary && node.area.is_empty()
}

#[must_use]
pub fn binds(actor: &str, node: &Node) -> bool {
    actor != HUMAN && of_project(node)
}

#[must_use]
pub fn current(nodes: &[Node]) -> Option<&Node> {
    nodes
        .iter()
        .filter(|node| of_project(node) && node.status == Status::Current)
        .max_by_key(|node| node.created_seq)
}

#[must_use]
pub fn cited(text: &str) -> Vec<&str> {
    text.split(|character: char| !(character.is_ascii_alphanumeric() || character == '-' || character == '_'))
        .filter(|word| {
            word.split_once('-').is_some_and(|(_, rest)| {
                !rest.is_empty() && rest.chars().all(|character| character.is_ascii_alphanumeric())
            }) && Kind::of_id(word).is_some()
        })
        .collect()
}

pub fn succeeds(actor: &str, source: &Node, target: &Node) -> Result<(), Failure> {
    if actor == HUMAN || !of_project(target) || of_project(source) {
        return Ok(());
    }
    Err(Failure::new(
        Code::Refused,
        format!(
            "{} is the summary of the whole project, which only another summary of the whole project supersedes: \
             add that without --area, each line ending with the ids it rests on, like (g-1a2b, f-31cq)",
            target.id
        ),
    ))
}

pub fn sourced(body: &str, known: &BTreeSet<String>) -> Result<(), Failure> {
    if body.trim().is_empty() {
        return Err(Failure::new(
            Code::Argument,
            "the summary of the project has no line: give it --body, one line per goal, each ending with the ids \
             it rests on, like (g-1a2b, f-31cq)",
        ));
    }
    for (number, line) in body.lines().enumerate().filter(|(_, line)| !line.trim().is_empty()) {
        let ids = cited(line);
        if ids.is_empty() {
            return Err(Failure::new(
                Code::Argument,
                format!(
                    "line {} of the summary of the project names no node: end it with the ids it rests on, like \
                     (g-1a2b, f-31cq), or leave the claim out",
                    number + 1
                ),
            ));
        }
        if let Some(unknown) = ids.iter().find(|id| !known.contains(**id)) {
            return Err(Failure::new(
                Code::Argument,
                format!(
                    "the summary of the project names {unknown}, which is no node: hypha find finds the id it means"
                ),
            ));
        }
    }
    Ok(())
}

#[must_use]
pub fn entry(summary: &Node, runs: usize, ago: &str) -> String {
    format!(
        "THE PROJECT  {} \"{}\" sums up the whole project, written {ago}, {} ago: hypha show {} reads it first. \
         Where it and the graph disagree, the graph holds.",
        summary.id,
        summary.title,
        number(runs, "run", "runs"),
        summary.id
    )
}
