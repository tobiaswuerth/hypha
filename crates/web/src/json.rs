use core::hash::{Hash, Hasher};
use std::hash::DefaultHasher;

use hypha_app::{Arguments, Drive, Given, Role, Running, Snapshot, Spawned, Template, Traced};
use hypha_domain::answers::{Code, Failure};
use hypha_domain::audit::Concern;
use hypha_domain::defaults::{Defaults, describe};
use hypha_domain::policy::{KEYS, Policy};
use hypha_domain::render::agenda::Blocked;
use hypha_domain::states::TaskState;
use hypha_domain::values::{Agent, Change, Checkpoint, Claim, Job, Lease, Link, Node};
use serde_json::{Map, Value, json};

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
        "states": snapshot.states.iter().map(|(id, each)| (id.clone(), state(each))).collect::<Map<String, Value>>(),
        "blocked": snapshot.blocked.iter().map(blocked).collect::<Vec<Value>>(),
        "concerns": snapshot.concerns.iter().map(concern).collect::<Vec<Value>>(),
        "planner": snapshot.planner.as_ref().map(lease),
        "runs": snapshot.runs.iter().map(run).collect::<Vec<Value>>(),
        "jobs": snapshot.jobs.iter().map(job).collect::<Vec<Value>>(),
        "drive": drive(&snapshot.drive, snapshot.spent),
        "policy": policy(&snapshot.policy),
    })
}

const MINUTE: i64 = 60;

#[must_use]
pub fn stamped(look: &Value) -> String {
    let mut shown = look.clone();
    if let Some(now) = shown.get_mut("now") {
        *now = json!(now.as_i64().map(|seconds| seconds / MINUTE));
    }
    if let Some(nodes) = shown.get_mut("nodes").and_then(Value::as_array_mut) {
        for claim in nodes
            .iter_mut()
            .filter_map(|node| node.get_mut("claim"))
            .filter_map(Value::as_object_mut)
        {
            claim.remove("leaseUntil");
        }
    }
    if let Some(planner) = shown.get_mut("planner").and_then(Value::as_object_mut) {
        planner.remove("until");
    }
    let mut hasher = DefaultHasher::new();
    shown.to_string().hash(&mut hasher);
    format!("{:016x}", hasher.finish())
}

fn node(node: &Node) -> Value {
    json!({
        "id": node.id,
        "kind": node.kind.name(),
        "status": node.status.name(),
        "title": node.title,
        "body": node.body,
        "criterion": node.criterion,
        "refs": node.refs,
        "area": node.area,
        "tags": node.tags,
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

fn run(running: &Running) -> Value {
    let Running { run, minutes } = running;
    json!({
        "name": run.name,
        "command": run.command,
        "startedAt": run.started_at,
        "stop": run.stop,
        "minutes": minutes,
    })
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

fn state(state: &TaskState) -> Value {
    let (ids, by, count) = match state {
        TaskState::Waits(ids) | TaskState::Deadlocked(ids) => (ids.clone(), "", 0),
        TaskState::Stuck(runs) => (Vec::new(), "", *runs),
        TaskState::Running(runner) => (Vec::new(), runner.as_str(), 0),
        TaskState::Review(findings) => (Vec::new(), "", *findings),
        TaskState::Ready
        | TaskState::Planning
        | TaskState::Moot
        | TaskState::Later
        | TaskState::Done
        | TaskState::Dropped => (Vec::new(), "", 0),
    };
    json!({ "name": state.name(), "ids": ids, "by": by, "count": count })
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
        "asking": concern.asking,
    })
}

fn lease(lease: &Lease) -> Value {
    json!({ "owner": lease.owner, "until": lease.until })
}

fn job(job: &Job) -> Value {
    json!({
        "n": job.n,
        "name": job.name,
        "role": job.profile,
        "node": job.node,
        "startedAt": job.started_at,
        "endedAt": job.ended_at,
        "ending": job.ending,
        "result": job.result,
    })
}

fn drive(drive: &Drive, spent: usize) -> Value {
    json!({
        "on": drive.on,
        "agents": drive.agents,
        "runs": drive.runs,
        "spent": spent,
        "command": drive.command,
        "model": drive.model,
        "said": drive.said,
        "saidAt": drive.said_at,
        "checkSeconds": drive.check_seconds,
    })
}

#[must_use]
pub fn defaulted(defaults: &Defaults) -> Value {
    json!({
        "command": defaults.command,
        "model": defaults.model,
        "agents": defaults.agents,
        "runs": defaults.runs,
        "checkSeconds": defaults.check_seconds,
        "text": describe(defaults),
    })
}

pub fn policy(policy: &Policy) -> Vec<Value> {
    KEYS.iter()
        .map(|key| {
            let limit = key.limit();
            json!({
                "key": limit.name,
                "value": policy.get(*key),
                "default": limit.usual(),
                "unit": limit.unit.name(),
                "meaning": limit.summary,
                "least": limit.least,
                "most": limit.most,
            })
        })
        .collect()
}

#[must_use]
pub fn template(template: &Template) -> Value {
    json!({ "name": template.name, "command": template.command })
}

#[must_use]
pub fn role(role: &Role) -> Value {
    json!({
        "name": role.profile.name,
        "summary": role.profile.summary,
        "when": role.profile.when,
        "model": role.model,
        "arguments": role.arguments,
        "actions": role.actions.join(", "),
        "minutes": role.minutes,
        "prompt": role.prompt,
        "edited": role.edited,
    })
}

#[must_use]
pub fn traced(read: &Traced, processes: &[Spawned]) -> Value {
    json!({
        "text": read.text,
        "next": read.next,
        "more": read.more,
        "processes": processes.iter().map(process).collect::<Vec<Value>>(),
    })
}

fn process(spawned: &Spawned) -> Value {
    json!({
        "pid": spawned.pid,
        "parent": spawned.parent,
        "name": spawned.name,
        "seconds": spawned.seconds,
    })
}

pub fn arguments(given: &Value) -> Result<Arguments, Failure> {
    let mut arguments = Arguments::default();
    let Some(object) = given.as_object() else {
        return Ok(arguments);
    };
    for (name, value) in object {
        let taken = match value {
            Value::String(text) => Given::Text(text.clone()),
            Value::Bool(flag) => Given::Flag(*flag),
            Value::Number(number) if number.is_i64() => Given::Number(number.as_i64().unwrap_or_default()),
            Value::Array(items) if items.iter().all(Value::is_string) => {
                Given::List(items.iter().filter_map(Value::as_str).map(str::to_owned).collect())
            }
            _ => {
                let message = format!(
                    "{name} is {value}, which no parameter takes: pass a string, a whole number, true or false, or a \
                     list of strings"
                );
                return Err(Failure::new(Code::Argument, message));
            }
        };
        arguments.insert(name, taken);
    }
    Ok(arguments)
}
