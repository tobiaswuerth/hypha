use std::collections::BTreeSet;

use hypha_domain::answers::Failure;
use hypha_domain::kinds::Kind;
use hypha_domain::render::delta::{News, delta};
use hypha_domain::statuses::{Status, moved};
use hypha_domain::values::{Agent, Change, Node, Operation};
use hypha_store::{Filter, Ledger};

use crate::{Call, MCP_LEASE_SECONDS};

pub fn contact(ledger: &mut Ledger<'_>, call: &Call) -> Result<(Agent, bool), Failure> {
    let known = ledger.agent(&call.actor)?;
    let first = known.is_none();
    let agent = match known {
        Some(agent) => agent,
        None => Agent {
            name: call.actor.clone(),
            seen: ledger.newest()?,
            last_at: call.now,
            session: call.session,
        },
    };
    if first {
        ledger.register(&agent)?;
    }
    Ok((agent, first))
}

pub fn met(ledger: &mut Ledger<'_>, call: &Call) -> Result<(), Failure> {
    contact(ledger, call)?;
    ledger.record(&call.actor, call.session, call.now)?;
    Ok(())
}

pub fn tail(ledger: &mut Ledger<'_>, call: &Call) -> Result<Vec<String>, Failure> {
    let actor = call.actor.as_str();
    ledger.renew(actor, call.session, call.now.saturating_add(call.setting.lease))?;
    let newest = ledger.newest()?;
    let (agent, first) = contact(ledger, call)?;
    let crowded = agent.crowded(call.session, call.now, MCP_LEASE_SECONDS);
    ledger.record(actor, call.session, call.now)?;
    let changes = ledger.changes(agent.seen)?;
    let hinted = Filter {
        kind: Some(Kind::Hint),
        status: Some(Status::Active),
        recipient: Some(actor.to_owned()),
        ..Filter::default()
    };
    let hints = ledger.nodes(&hinted)?;
    let nodes = entities(ledger, &changes, actor)?;
    let news = News {
        actor: actor.to_owned(),
        first,
        crowded,
        seen: agent.seen,
        hints,
        changes,
        nodes,
    };
    let delta = delta(&news);
    ledger.advance(actor, newest)?;
    for hint in &delta.shown {
        acknowledge(ledger, hint, call)?;
    }
    Ok(delta.lines)
}

fn entities(ledger: &Ledger<'_>, changes: &[Change], actor: &str) -> Result<Vec<Node>, Failure> {
    let ids: BTreeSet<&str> = changes
        .iter()
        .filter(|change| change.actor != actor)
        .map(|change| change.entity.as_str())
        .collect();
    let mut nodes = Vec::new();
    for id in ids {
        nodes.extend(ledger.node(id)?);
    }
    Ok(nodes)
}

pub fn acknowledge(ledger: &mut Ledger<'_>, hint: &str, call: &Call) -> Result<(), Failure> {
    ledger.set_status(hint, Status::Acknowledged, call.now)?;
    let change = Change {
        seq: 0,
        at: call.now,
        actor: call.actor.clone(),
        entity: hint.to_owned(),
        operation: Operation::Status,
        detail: moved(Status::Active, Status::Acknowledged),
    };
    ledger.append(&change)?;
    Ok(())
}
