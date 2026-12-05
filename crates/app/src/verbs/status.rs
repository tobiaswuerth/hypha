use hypha_domain::answers::Failure;
use hypha_domain::kinds::Kind;
use hypha_domain::limits::IDLE_SECONDS;
use hypha_domain::planning::PLAN;
use hypha_domain::policy::policy;
use hypha_domain::render::orient::Busy;
use hypha_domain::render::overview::{Overview, Sent, Worker, overview};
use hypha_domain::statuses::{Status, moved};
use hypha_domain::values::{Node, Operation};
use hypha_store::{Filter, Ledger};

use crate::graph::last_checkpoint;
use crate::plan::idle;
use crate::ready::{blocked, candidates};
use crate::survey::concerns;
use crate::table::{Context, Opening, Tail, Verb};

pub const STATUS: Verb = Verb {
    name: "status",
    summary: "What are the agents doing, and what needs me?",
    agents: false,
    tail: Tail::Inline,
    opening: Opening::Find,
    parameters: &[],
    run,
    salvage: None,
};

pub fn run(ledger: &mut Ledger<'_>, context: &Context<'_>) -> Result<String, Failure> {
    let call = context.call;
    let (actor, now) = (call.actor.as_str(), call.now);
    let live = ledger.live_claims(now)?;
    let policy = policy(&ledger.settings()?);
    let mut workers = Vec::new();
    for agent in ledger.agents()? {
        let mut claims = Vec::new();
        for task in live.iter().filter(|task| owned(task, &agent.name)) {
            let checkpoint = last_checkpoint(ledger, &task.id)?;
            claims.push(Busy {
                task: task.clone(),
                checkpoint,
            });
        }
        if agent.name != actor || !claims.is_empty() {
            workers.push(Worker { agent, claims });
        }
    }
    let asked = Filter {
        kind: Some(Kind::Question),
        status: Some(Status::Open),
        recipient: Some(actor.to_owned()),
        ..Filter::default()
    };
    let view = Overview {
        workers,
        lease: ledger.lease(PLAN)?,
        ready: candidates(ledger, actor, now, &policy)?,
        blocked: blocked(ledger)?,
        asked: ledger.nodes(&asked)?,
        concerns: concerns(ledger, actor, now)?,
        hints: sent(ledger, actor)?,
        idle: idle(ledger, call)?,
        idle_seconds: IDLE_SECONDS.seconds(),
        delta: context.delta.map(<[String]>::to_vec),
        now,
    };
    Ok(overview(&view))
}

fn owned(task: &Node, name: &str) -> bool {
    task.claim.as_ref().is_some_and(|claim| claim.owner == name)
}

fn sent(ledger: &Ledger<'_>, actor: &str) -> Result<Vec<Sent>, Failure> {
    let filter = Filter {
        kind: Some(Kind::Hint),
        author: Some(actor.to_owned()),
        ..Filter::default()
    };
    let acknowledged = moved(Status::Active, Status::Acknowledged);
    let mut sent = Vec::new();
    for hint in ledger.nodes(&filter)? {
        if hint.status == Status::Expired {
            continue;
        }
        let delivered = ledger
            .history(&hint.id)?
            .into_iter()
            .find(|change| change.operation == Operation::Status && change.detail == acknowledged)
            .map(|change| change.at);
        sent.push(Sent { hint, delivered });
    }
    Ok(sent)
}
