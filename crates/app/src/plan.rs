use hypha_domain::answers::Failure;
use hypha_domain::kinds::Kind;
use hypha_domain::planning::{PLAN, Turn, fresh, turn};
use hypha_domain::relations::Relation;
use hypha_domain::render::agenda::{Agenda, Waiting, agenda};
use hypha_domain::render::orient::Progress;
use hypha_domain::statuses::Status;
use hypha_domain::values::{Lease, Node};
use hypha_domain::work::unplanned;
use hypha_store::Ledger;

use crate::Call;
use crate::graph::{inward, of_kind, outward};
use crate::ready::{blocked, others};

pub fn due(ledger: &Ledger<'_>, call: &Call) -> Result<bool, Failure> {
    let own = ledger
        .lease(PLAN)?
        .is_some_and(|held| held.owner == call.actor && held.until > call.now);
    if own {
        return Ok(false);
    }
    for goal in ledger.nodes(&of_kind(Kind::Goal, Some(Status::Open)))? {
        if unplanned(&progress(ledger, goal)?) {
            return Ok(matches!(round(ledger, call)?, Turn::Plan(_)));
        }
    }
    Ok(false)
}

pub fn plannable(ledger: &Ledger<'_>, call: &Call, ready: usize) -> Result<bool, Failure> {
    if ready > 0 {
        return due(ledger, call);
    }
    let open = ledger.nodes(&of_kind(Kind::Goal, Some(Status::Open)))?;
    Ok(!open.is_empty() && matches!(round(ledger, call)?, Turn::Plan(_)))
}

pub fn plan(ledger: &mut Ledger<'_>, call: &Call, claim: bool, ready: usize) -> Result<String, Failure> {
    let goals = ledger.nodes(&of_kind(Kind::Goal, None))?;
    let mut open = Vec::new();
    for goal in goals.iter().filter(|goal| goal.status == Status::Open) {
        open.push(progress(ledger, goal.clone())?);
    }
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
        ready,
        now: call.now,
    };
    Ok(agenda(&view))
}

pub fn idle(ledger: &Ledger<'_>, call: &Call) -> Result<Option<Lease>, Failure> {
    Ok(match round(ledger, call)? {
        Turn::Idle(held) => Some(held),
        Turn::Plan(_) | Turn::Busy(_) => None,
    })
}

fn round(ledger: &Ledger<'_>, call: &Call) -> Result<Turn, Failure> {
    let lease = ledger.lease(PLAN)?;
    let news = match &lease {
        Some(held) => fresh(&ledger.changes(held.seq)?),
        None => true,
    };
    Ok(turn(lease.as_ref(), &call.actor, call.now, ledger.newest()?, news))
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
