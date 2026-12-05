use crate::jobs::running;
use crate::kinds::Kind;
use crate::profiles::DECIDE;
use crate::statuses::Status;
use crate::values::{EVERYONE, HUMAN, Job, Node};

pub const MOST_RECENT: usize = 5;
pub const YOURS: &str = "yours";

#[must_use]
pub fn addressed(node: &Node) -> bool {
    node.kind == Kind::Question && (node.recipient == HUMAN || node.recipient == EVERYONE)
}

#[must_use]
pub fn reaches(question: &Node, counted: Option<&Deciding>, driven: bool) -> bool {
    let theirs = question.recipient == HUMAN || (driven && question.recipient == EVERYONE);
    let decided = counted.is_none_or(|count| !driven || count.runs >= count.most);
    question.kind == Kind::Question && question.status == Status::Open && theirs && decided
}

#[must_use]
pub fn yours(question: &Node) -> bool {
    question.tags.iter().any(|tag| tag == YOURS)
}

#[must_use]
pub fn most(question: &Node, usual: usize) -> usize {
    usual + usize::from(yours(question))
}

#[must_use]
pub fn decisions(question: &Node, jobs: &[Job], live: &[String]) -> usize {
    jobs.iter()
        .filter(|job| took(job, question) && job.started_seq >= question.created_seq && !running(job, live))
        .count()
}

#[must_use]
pub fn awaits_decision(question: &Node, jobs: &[Job], live: &[String], usual: usize) -> bool {
    question.status == Status::Open && addressed(question) && decisions(question, jobs, live) < most(question, usual)
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Deciding {
    pub question: String,
    pub runs: usize,
    pub most: usize,
    pub yours: bool,
}

#[must_use]
pub fn deciding(question: &Node, jobs: &[Job], live: &[String], usual: usize) -> Deciding {
    Deciding {
        question: question.id.clone(),
        runs: decisions(question, jobs, live),
        most: most(question, usual),
        yours: yours(question),
    }
}

#[must_use]
pub fn latest(answers: &[Node]) -> Option<&Node> {
    answers.iter().max_by_key(|answer| answer.created_seq)
}

#[must_use]
pub fn awaits_follow_up(question: &Node, answers: &[Node], jobs: &[Job]) -> bool {
    let Some(answer) = latest(answers) else {
        return false;
    };
    question.status == Status::Answered
        && answer.author == HUMAN
        && !jobs
            .iter()
            .any(|job| took(job, question) && job.started_seq >= answer.created_seq)
}

#[must_use]
pub fn busy(jobs: &[Job], live: &[String]) -> bool {
    jobs.iter().any(|job| job.profile == DECIDE.name && running(job, live))
}

#[must_use]
pub fn newest<'a>(nodes: &'a [Node], area: &str) -> Vec<&'a Node> {
    let mut found: Vec<&Node> = nodes
        .iter()
        .filter(|node| {
            matches!(node.kind, Kind::Decision | Kind::Finding) && node.status.current() && node.area == area
        })
        .collect();
    found.sort_by_key(|node| std::cmp::Reverse(node.created_seq));
    found.truncate(MOST_RECENT);
    found
}

fn took(job: &Job, question: &Node) -> bool {
    job.profile == DECIDE.name && job.node == question.id
}
