use hypha_domain::answers::Failure;
use hypha_domain::audit::audit;
use hypha_domain::kinds::Kind;
use hypha_domain::policy::policy;
use hypha_domain::relations::Relation;
use hypha_domain::render::orient::{Busy, Holding, Orientation, Progress, listed, orientation};
use hypha_domain::statuses::Status;
use hypha_domain::values::EVERYONE;
use hypha_domain::work;
use hypha_store::{Filter, Ledger};

use crate::graph::{claimed_seq, inward, last_checkpoint};
use crate::observation;
use crate::plan::{idle, progress};
use crate::ready::{candidates, others};
use crate::survey::survey;
use crate::table::{Context, Opening, Tail, Verb};
use crate::tail::acknowledge;

pub const ORIENT: Verb = Verb {
    name: "orient",
    summary: "Where am I, and does anything need my attention?",
    agents: true,
    tail: Tail::Inline,
    opening: Opening::Find,
    parameters: &[],
    run,
    salvage: None,
};

pub fn run(ledger: &mut Ledger<'_>, context: &Context<'_>) -> Result<String, Failure> {
    let call = context.call;
    let actor = call.actor.as_str();
    let mut hints = ledger.nodes(&filter(Kind::Hint, Status::Active, Some(actor)))?;
    hints.extend(ledger.nodes(&filter(Kind::Hint, Status::Active, Some(EVERYONE)))?);
    if context.delta.is_some() {
        for hint in listed(&hints, actor) {
            acknowledge(ledger, &hint.id, call)?;
        }
    }
    let survey = survey(ledger, actor, call.now)?;
    let policy = policy(&ledger.settings()?);
    let view = Orientation {
        project: context.site.project.display().to_string(),
        actor: actor.to_owned(),
        named: call.named,
        holdings: holdings(ledger, actor)?,
        asked: ledger.nodes(&filter(Kind::Question, Status::Open, Some(actor)))?,
        hints,
        goals: goals(ledger)?,
        delta: context.delta.map(<[String]>::to_vec),
        others: busy(ledger, actor, call.now)?,
        ready: candidates(ledger, actor, call.now, &policy)?,
        concerns: audit(&survey),
        nodes: survey.nodes,
        observation: observation(context.site),
        idle: idle(ledger, call)?,
        session: call.session,
        now: call.now,
    };
    Ok(orientation(&view))
}

fn filter(kind: Kind, status: Status, recipient: Option<&str>) -> Filter {
    Filter {
        kind: Some(kind),
        status: Some(status),
        recipient: recipient.map(str::to_owned),
        ..Filter::default()
    }
}

fn holdings(ledger: &Ledger<'_>, actor: &str) -> Result<Vec<Holding>, Failure> {
    let mut holdings = Vec::new();
    for task in ledger.claims(actor)? {
        let checkpoint = work::last_checkpoint(&ledger.checkpoints(&task.id)?).cloned();
        let since = claimed_seq(ledger, &task.id)?;
        let mut recorded = inward(ledger, &task.id, Relation::DerivedFrom)?;
        recorded.retain(|node| node.created_seq > since);
        holdings.push(Holding {
            task,
            checkpoint,
            recorded,
        });
    }
    Ok(holdings)
}

fn goals(ledger: &Ledger<'_>) -> Result<Vec<Progress>, Failure> {
    let mut goals = Vec::new();
    for goal in ledger.nodes(&filter(Kind::Goal, Status::Open, None))? {
        goals.push(progress(ledger, goal)?);
    }
    Ok(goals)
}

fn busy(ledger: &Ledger<'_>, actor: &str, now: i64) -> Result<Vec<Busy>, Failure> {
    let mut busy = Vec::new();
    for task in others(ledger, actor, now)? {
        let checkpoint = last_checkpoint(ledger, &task.id)?;
        busy.push(Busy { task, checkpoint });
    }
    Ok(busy)
}
