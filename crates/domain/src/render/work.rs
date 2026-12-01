use crate::ago::lease;
use crate::render::delta::MOST_DELTA;
use crate::render::line::{header, line};
use crate::render::lists::{DOT, cut, section};
use crate::render::show::unproven;
use crate::values::Node;
use crate::work::Ending;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Conclusion {
    pub ending: Ending,
    pub task: Node,
    pub checkpoint: Option<usize>,
    pub findings: Vec<Node>,
    pub unproven: Vec<String>,
    pub ready: Vec<Node>,
    pub tests: Vec<Node>,
    pub goals: Vec<Node>,
    pub now: i64,
}

#[must_use]
pub fn saved(task: &Node, count: usize, now: i64) -> String {
    let left = task.claim.as_ref().map_or_else(String::new, |claim| {
        format!("{DOT}lease {}", lease(claim.lease_until, now))
    });
    format!("saved checkpoint {count} of {}{left}\n", task.id)
}

#[must_use]
pub fn conclusion(conclusion: &Conclusion) -> String {
    let task = &conclusion.task;
    let mut text = format!("{} {}\n", conclusion.ending.word(), header(task));
    if let Some(count) = conclusion.checkpoint {
        text.push_str(&saved(task, count, conclusion.now));
    }
    let findings: Vec<String> = conclusion.findings.iter().map(|node| line(node, &[])).collect();
    let ready: Vec<String> = conclusion.ready.iter().map(|node| line(node, &[])).collect();
    let tests: Vec<String> = conclusion
        .tests
        .iter()
        .map(|node| {
            format!(
                "{}: hypha update {} --status supported, or refuted",
                line(node, &[]),
                node.id
            )
        })
        .collect();
    let goals: Vec<String> = conclusion
        .goals
        .iter()
        .map(|node| {
            format!(
                "{}: all its tasks are settled; check its criterion, then hypha update {} --status met",
                line(node, &[]),
                node.id
            )
        })
        .collect();
    let tested = format!("hypha find --linked {} --relation tests", task.id);
    for (label, lines) in [
        ("findings", findings),
        ("ready now", cut(&ready, MOST_DELTA, "hypha next")),
        ("tests", cut(&tests, MOST_DELTA, &tested)),
        ("goals", cut(&goals, MOST_DELTA, "hypha find --kind goal --status open")),
    ] {
        if !lines.is_empty() {
            text.push_str(&section(label, &lines));
        }
    }
    for id in &conclusion.unproven {
        text.push_str("! ");
        text.push_str(&unproven(id));
        text.push('\n');
    }
    text
}
