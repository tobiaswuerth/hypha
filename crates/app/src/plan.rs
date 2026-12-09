use hypha_domain::answers::Failure;
use hypha_domain::jobs::told;
use hypha_domain::kinds::Kind;
use hypha_domain::limits::PLAN_SECONDS;
use hypha_domain::planning::{PLAN, Turn, heard, heeded, onlooked, owed, rounds_since, turn, undecided};
use hypha_domain::policy::Policy;
use hypha_domain::proofs::failed_since;
use hypha_domain::relations::Relation;
use hypha_domain::render::agenda::{Agenda, Answered, Later, Left, Stuck, Waiting, agenda};
use hypha_domain::render::orient::Progress;
use hypha_domain::statuses::Status;
use hypha_domain::values::{HUMAN, Lease, Node};
use hypha_domain::waiting::unseen;
use hypha_domain::work::{complete, last_checkpoint, unplanned};
use hypha_store::Ledger;

use crate::Call;
use crate::graph::{inward, of_kind, outward};
use crate::ready::{NO_NODE, blocked, others};
use crate::records::Records;
use crate::waits::cycles;

pub fn due(ledger: &Ledger<'_>, call: &Call) -> Result<bool, Failure> {
    let own = ledger
        .lease(PLAN)?
        .is_some_and(|held| held.owner == call.actor && held.until > call.now);
    if own {
        return Ok(false);
    }
    let open = ledger.nodes(&of_kind(Kind::Goal, Some(Status::Open)))?;
    let mut wanted = !open.is_empty() && !cycles(ledger)?.is_empty();
    for goal in open {
        wanted = wanted || unplanned(&progress(ledger, goal)?);
    }
    Ok(wanted && matches!(round(ledger, call)?, Turn::Plan(_)))
}

pub fn replannable(ledger: &Ledger<'_>, call: &Call) -> Result<bool, Failure> {
    let open = ledger.nodes(&of_kind(Kind::Goal, Some(Status::Open)))?;
    Ok(!open.is_empty() && matches!(round(ledger, call)?, Turn::Plan(_)))
}

pub struct Wanted {
    pub claim: bool,
    pub ready: usize,
    pub minutes: u32,
    pub policy: Policy,
    pub agents: usize,
}

pub fn plan(ledger: &mut Ledger<'_>, call: &Call, asked: &Wanted) -> Result<String, Failure> {
    let Wanted {
        claim,
        ready,
        minutes,
        policy,
        agents,
    } = *asked;
    let goals = ledger.nodes(&of_kind(Kind::Goal, None))?;
    let mut open = Vec::new();
    for goal in goals.iter().filter(|goal| goal.status == Status::Open) {
        open.push(progress(ledger, goal.clone())?);
    }
    let before = ledger.lease(PLAN)?;
    let turn = round(ledger, call)?;
    if let (true, false, Turn::Plan(taken)) = (claim, open.is_empty(), &turn) {
        ledger.take_lease(taken, call.now)?;
    }
    let mut hypotheses = Vec::new();
    for hypothesis in ledger.nodes(&of_kind(Kind::Hypothesis, Some(Status::Open)))? {
        if inward(ledger, &hypothesis.id, Relation::Tests)?.is_empty() {
            hypotheses.push(hypothesis);
        }
    }
    let view = Agenda {
        closed: goals.len().saturating_sub(open.len()),
        goals: open,
        waiting: waiting(ledger, &others(ledger, &call.actor, call.now)?)?,
        turn,
        claim,
        questions: ledger.nodes(&of_kind(Kind::Question, Some(Status::Open)))?,
        hypotheses,
        blocked: blocked(ledger)?,
        claims: ledger.live_claims(call.now)?,
        deadlocks: cycles(ledger)?,
        unfinished: unfinished(ledger, policy.attempts)?,
        stuck: stuck(ledger, policy.attempts)?,
        unmet: unmet(ledger)?.into_iter().map(|(goal, _)| goal).collect(),
        answered: answered(ledger, before.as_ref())?,
        later: later(ledger)?,
        proofs: ledger.proofs()?,
        ready,
        minutes,
        tasks: policy.tasks,
        agents,
        human: call.actor == HUMAN,
        now: call.now,
    };
    Ok(agenda(&view))
}

fn unfinished(ledger: &Ledger<'_>, attempts: usize) -> Result<Vec<Left>, Failure> {
    let records = Records::read(ledger)?;
    let mut left = Vec::new();
    for task in ledger.nodes(&of_kind(Kind::Task, Some(Status::Open)))? {
        if records.stalled(&task.id, attempts).is_none() && records.unfinished(&task.id) {
            let notes = ledger.checkpoints(&task.id)?;
            let note = last_checkpoint(&notes).cloned();
            left.push(Left { task, note });
        }
    }
    Ok(left)
}

fn stuck(ledger: &Ledger<'_>, attempts: usize) -> Result<Vec<Stuck>, Failure> {
    let records = Records::read(ledger)?;
    let mut stuck = Vec::new();
    for task in ledger.nodes(&of_kind(Kind::Task, Some(Status::Open)))? {
        let Some(stall) = records.stalled(&task.id, attempts) else {
            continue;
        };
        let left = told(&ledger.checkpoints(&task.id)?, attempts)
            .into_iter()
            .cloned()
            .collect();
        stuck.push(Stuck {
            task,
            runs: stall.runs,
            left,
        });
    }
    Ok(stuck)
}

fn answered(ledger: &Ledger<'_>, lease: Option<&Lease>) -> Result<Vec<Answered>, Failure> {
    let rounds = ledger.jobs_of(NO_NODE)?;
    let mut found = Vec::new();
    for question in ledger.nodes(&of_kind(Kind::Question, Some(Status::Answered)))? {
        let answers = inward(ledger, &question.id, Relation::Answers)?;
        let newest = answers
            .into_iter()
            .filter(|answer| answer.author == HUMAN)
            .max_by_key(|answer| answer.created_seq);
        if let Some(answer) = newest.filter(|answer| !heard(answer, &rounds, lease)) {
            found.push(Answered { question, answer });
        }
    }
    Ok(found)
}

fn later(ledger: &Ledger<'_>) -> Result<Vec<Later>, Failure> {
    let mut parked = Vec::new();
    for task in ledger.nodes(&of_kind(Kind::Task, Some(Status::Later)))? {
        let serves = outward(ledger, &task.id, Relation::PartOf)?
            .into_iter()
            .filter(|goal| goal.kind == Kind::Goal && goal.status == Status::Open)
            .map(|goal| goal.id)
            .collect();
        parked.push(Later { item: task, serves });
    }
    for goal in ledger.nodes(&of_kind(Kind::Goal, Some(Status::Later)))? {
        parked.push(Later {
            item: goal,
            serves: Vec::new(),
        });
    }
    Ok(parked)
}

pub fn idle(ledger: &Ledger<'_>, call: &Call) -> Result<Option<Lease>, Failure> {
    Ok(match round(ledger, call)? {
        Turn::Idle(held) => Some(held),
        Turn::Plan(_) | Turn::Busy(_) => None,
    })
}

pub fn round(ledger: &Ledger<'_>, call: &Call) -> Result<Turn, Failure> {
    let (lease, news) = news(ledger)?;
    Ok(turn(
        lease.as_ref(),
        &call.actor,
        call.now,
        ledger.newest()?,
        news,
        PLAN_SECONDS.seconds(),
    ))
}

pub fn onlooker(ledger: &Ledger<'_>, now: i64) -> Result<Option<Turn>, Failure> {
    let (lease, news) = news(ledger)?;
    Ok(onlooked(lease.as_ref(), now, news))
}

fn news(ledger: &Ledger<'_>) -> Result<(Option<Lease>, bool), Failure> {
    let lease = ledger.lease(PLAN)?;
    let news = match &lease {
        Some(held) => {
            let rounds = ledger.jobs_of(NO_NODE)?;
            let weighty = failed_since(&ledger.proofs()?, held.until)
                || unseen(&cycles(ledger)?, held.seq)
                || undecided(
                    &ledger.nodes(&of_kind(Kind::Question, Some(Status::Open)))?,
                    &rounds,
                    Some(held),
                )
                || settling(ledger)?
                    .iter()
                    .any(|(_, changed)| owed(*changed, held.seq, &rounds));
            heeded(&rounds, &ledger.changes(held.seq)?, weighty)
        }
        None => true,
    };
    Ok((lease, news))
}

pub fn unmet(ledger: &Ledger<'_>) -> Result<Vec<(Progress, usize)>, Failure> {
    let rounds = ledger.jobs_of(NO_NODE)?;
    Ok(settling(ledger)?
        .into_iter()
        .map(|(goal, changed)| (goal, rounds_since(changed, &rounds)))
        .filter(|(_, since)| *since > 0)
        .collect())
}

fn settling(ledger: &Ledger<'_>) -> Result<Vec<(Progress, i64)>, Failure> {
    let mut settled = Vec::new();
    for goal in ledger.nodes(&of_kind(Kind::Goal, Some(Status::Open)))? {
        let goal = progress(ledger, goal)?;
        if complete(&goal) {
            let mut changed = last_change(ledger, &goal.goal.id)?;
            for task in &goal.tasks {
                changed = changed.max(last_change(ledger, &task.id)?);
            }
            settled.push((goal, changed));
        }
    }
    Ok(settled)
}

fn last_change(ledger: &Ledger<'_>, id: &str) -> Result<i64, Failure> {
    Ok(ledger
        .history(id)?
        .iter()
        .map(|change| change.seq)
        .max()
        .unwrap_or_default())
}

pub fn progress(ledger: &Ledger<'_>, goal: Node) -> Result<Progress, Failure> {
    let mut tasks = inward(ledger, &goal.id, Relation::PartOf)?;
    tasks.retain(|task| task.kind == Kind::Task);
    Ok(Progress { goal, tasks })
}

fn waiting(ledger: &Ledger<'_>, others: &[Node]) -> Result<Vec<Waiting>, Failure> {
    let mut waiting = Vec::new();
    for task in others {
        let mut blocked = outward(ledger, &task.id, Relation::Blocks)?;
        blocked.retain(|target| target.status == Status::Open);
        if !blocked.is_empty() {
            waiting.push(Waiting {
                task: task.clone(),
                waiting: blocked,
            });
        }
    }
    Ok(waiting)
}
