use hypha_domain::answers::Failure;
use hypha_domain::decisions::{Deciding, addressed, awaits_decision, awaits_follow_up, busy, deciding, latest, newest};
use hypha_domain::drive::drive;
use hypha_domain::kinds::Kind;
use hypha_domain::policy::Policy;
use hypha_domain::relations::Relation;
use hypha_domain::render::decisions::matter as rendered;
use hypha_domain::statuses::Status;
use hypha_domain::values::{Job, Node};
use hypha_store::Ledger;

use crate::graph::{inward, of_kind};
use crate::ready::live;
use crate::verbs::show::displayed;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Undecided {
    pub question: Node,
    pub answer: Option<Node>,
}

pub fn pending(ledger: &Ledger<'_>, now: i64, policy: &Policy) -> Result<Option<Undecided>, Failure> {
    if !drive(&ledger.settings()?).on {
        return Ok(None);
    }
    let live = live(ledger, now)?;
    if deciding_now(ledger, &live)? {
        return Ok(None);
    }
    for question in questions(ledger, Status::Answered)? {
        let answers = inward(ledger, &question.id, Relation::Answers)?;
        if awaits_follow_up(&question, &answers, &ledger.jobs_of(&question.id)?) {
            let answer = latest(&answers).cloned();
            return Ok(Some(Undecided { question, answer }));
        }
    }
    for question in questions(ledger, Status::Open)? {
        if awaits_decision(&question, &ledger.jobs_of(&question.id)?, &live, policy.decisions) {
            return Ok(Some(Undecided { question, answer: None }));
        }
    }
    Ok(None)
}

pub fn awaiting(ledger: &Ledger<'_>, now: i64, policy: &Policy) -> Result<Vec<Deciding>, Failure> {
    let live = live(ledger, now)?;
    let mut waiting = Vec::new();
    for question in questions(ledger, Status::Open)? {
        if addressed(&question) {
            waiting.push(deciding(
                &question,
                &ledger.jobs_of(&question.id)?,
                &live,
                policy.decisions,
            ));
        }
    }
    Ok(waiting)
}

pub fn matter(ledger: &Ledger<'_>, pending: &Undecided, now: i64) -> Result<String, Failure> {
    let shown = displayed(ledger, pending.question.clone(), None, now)?;
    let mut nodes = ledger.nodes(&of_kind(Kind::Decision, None))?;
    nodes.extend(ledger.nodes(&of_kind(Kind::Finding, None))?);
    let recent = newest(&nodes, &pending.question.area);
    Ok(rendered(&pending.question, &shown, pending.answer.as_ref(), &recent))
}

fn deciding_now(ledger: &Ledger<'_>, live: &[String]) -> Result<bool, Failure> {
    let mut jobs: Vec<Job> = Vec::new();
    for name in live {
        jobs.extend(ledger.live_job(name)?);
    }
    Ok(busy(&jobs, live))
}

fn questions(ledger: &Ledger<'_>, status: Status) -> Result<Vec<Node>, Failure> {
    let mut questions = ledger.nodes(&of_kind(Kind::Question, Some(status)))?;
    questions.sort_by_key(|question| question.created_seq);
    Ok(questions)
}
