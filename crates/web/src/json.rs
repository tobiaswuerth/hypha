use hypha_app::Snapshot;
use hypha_domain::audit::Concern;
use hypha_domain::render::agenda::Blocked;
use hypha_domain::values::{Agent, Change, Checkpoint, Claim, Lease, Link, Node, Run};
use serde_json::{Value, json};

#[must_use]
pub fn pictured(snapshot: &Snapshot) -> Value {
    json!({
        "project": snapshot.project.display().to_string(),
        "store": snapshot.store.display().to_string(),
        "now": snapshot.now,
        "seq": snapshot.seq,
        "nodes": snapshot.nodes.iter().map(node).collect::<Vec<Value>>(),
        "links": snapshot.links.iter().map(link).collect::<Vec<Value>>(),
        "agents": snapshot.agents.iter().map(agent).collect::<Vec<Value>>(),
        "checkpoints": snapshot.checkpoints.iter().map(checkpoint).collect::<Vec<Value>>(),
        "changes": snapshot.changes.iter().map(change).collect::<Vec<Value>>(),
        "ready": snapshot.ready,
        "blocked": snapshot.blocked.iter().map(blocked).collect::<Vec<Value>>(),
        "concerns": snapshot.concerns.iter().map(concern).collect::<Vec<Value>>(),
        "planner": snapshot.planner.as_ref().map(lease),
        "runs": snapshot.runs.iter().map(run).collect::<Vec<Value>>(),
    })
}

fn node(node: &Node) -> Value {
    json!({
        "id": node.id,
        "kind": node.kind.name(),
        "status": node.status.name(),
        "title": node.title,
        "area": node.area,
        "priority": node.priority,
        "author": node.author,
        "recipient": node.recipient,
        "createdAt": node.created_at,
        "createdSeq": node.created_seq,
        "updatedAt": node.updated_at,
        "review": node.review,
        "claim": node.claim.as_ref().map(claim),
    })
}

fn claim(claim: &Claim) -> Value {
    json!({ "owner": claim.owner, "leaseUntil": claim.lease_until, "takenAt": claim.taken_at })
}

fn link(link: &Link) -> Value {
    json!({
        "source": link.source,
        "relation": link.relation.name(),
        "target": link.target,
        "label": link.label,
    })
}

fn run(run: &Run) -> Value {
    json!({ "name": run.name, "command": run.command, "startedAt": run.started_at, "stop": run.stop })
}

fn agent(agent: &Agent) -> Value {
    json!({ "name": agent.name, "lastAt": agent.last_at })
}

fn checkpoint(checkpoint: &Checkpoint) -> Value {
    json!({
        "task": checkpoint.task,
        "agent": checkpoint.agent,
        "at": checkpoint.at,
        "done": checkpoint.done,
        "remaining": checkpoint.remaining,
        "decisions": checkpoint.decisions,
        "uncertain": checkpoint.uncertain,
    })
}

fn change(change: &Change) -> Value {
    json!({
        "seq": change.seq,
        "at": change.at,
        "actor": change.actor,
        "entity": change.entity,
        "operation": change.operation.name(),
        "detail": change.detail,
    })
}

fn blocked(blocked: &Blocked) -> Value {
    let blockers: Vec<&str> = blocked.blockers.iter().map(|node| node.id.as_str()).collect();
    json!({ "task": blocked.task.id, "blockers": blockers })
}

fn concern(concern: &Concern) -> Value {
    json!({
        "trouble": concern.trouble.label(),
        "subject": concern.subject,
        "command": concern.command,
    })
}

fn lease(lease: &Lease) -> Value {
    json!({ "owner": lease.owner, "until": lease.until })
}
