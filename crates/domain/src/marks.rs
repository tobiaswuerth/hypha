use crate::jobs::running;
use crate::profiles::REVIEW;
use crate::statuses::Status;
use crate::values::{Job, Node};

#[must_use]
pub const fn gone(status: Status) -> bool {
    matches!(status, Status::Retracted | Status::Superseded | Status::Dropped)
}

#[must_use]
pub const fn cleared(node: &Node) -> bool {
    !node.review || gone(node.status)
}

#[must_use]
pub const fn waiting(node: &Node, rechecks: usize, most: usize) -> bool {
    node.review && !gone(node.status) && rechecks < most
}

#[must_use]
pub fn rechecks(node: &Node, marked_seq: i64, jobs: &[Job], live: &[String]) -> usize {
    jobs.iter()
        .filter(|job| took(job, node) && job.started_seq >= marked_seq && !running(job, live))
        .count()
}

#[must_use]
pub fn awaits_recheck(node: &Node, marked_seq: i64, jobs: &[Job], live: &[String], most: usize) -> bool {
    let reviewing = jobs.iter().any(|job| took(job, node) && running(job, live));
    !reviewing && waiting(node, rechecks(node, marked_seq, jobs, live), most)
}

fn took(job: &Job, node: &Node) -> bool {
    job.profile == REVIEW.name && job.node == node.id
}
