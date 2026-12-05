use hypha_app::Flowing;
use hypha_domain::flow::{Bound, Edge, Station};
use hypha_domain::history::{Finish, Follow, RoleStats};
use hypha_domain::playbook::Shelved;
use serde_json::{Map, Value, json};

use crate::json::policy;

#[must_use]
pub fn flowed(flowing: &Flowing) -> Value {
    json!({
        "flow": {
            "nodes": flowing.flow.nodes.iter().map(node).collect::<Vec<Value>>(),
            "edges": flowing.flow.edges.iter().map(edge).collect::<Vec<Value>>(),
        },
        "stats": {
            "jobs": flowing.stats.jobs,
            "roles": flowing.stats.roles.iter().map(role).collect::<Vec<Value>>(),
            "transitions": flowing.stats.transitions.iter().map(transition).collect::<Vec<Value>>(),
        },
        "policy": policy(&flowing.policy),
        "drive": {
            "on": flowing.drive.on,
            "agents": flowing.drive.agents,
            "runs": flowing.drive.runs,
            "spent": flowing.spent,
            "checkSeconds": flowing.drive.check_seconds,
            "model": flowing.drive.model,
        },
        "playbooks": flowing.playbooks.iter().map(playbook).collect::<Vec<Value>>(),
    })
}

fn bound(bound: &Bound) -> Value {
    json!({
        "key": bound.key,
        "value": bound.value,
        "unit": bound.unit,
        "source": bound.source.name(),
        "editable": bound.source.editable(),
        "least": bound.least,
        "most": bound.most,
        "meaning": bound.meaning,
    })
}

fn node(node: &Station) -> Value {
    json!({
        "kind": node.kind.name(),
        "id": node.id,
        "label": node.label,
        "detail": node.detail,
        "limits": node.limits.iter().map(bound).collect::<Vec<Value>>(),
    })
}

fn edge(edge: &Edge) -> Value {
    json!({
        "from": edge.from,
        "to": edge.to,
        "label": edge.label,
        "order": edge.order,
        "limits": edge.limits.iter().map(bound).collect::<Vec<Value>>(),
    })
}

fn ending(ending: &Finish) -> Value {
    json!({ "result": ending.result, "count": ending.count })
}

fn role(stats: &RoleStats) -> Value {
    json!({
        "role": stats.role,
        "runs": stats.runs,
        "live": stats.live,
        "endings": stats.endings.iter().map(ending).collect::<Vec<Value>>(),
        "meanSeconds": stats.mean_seconds,
        "medianSeconds": stats.median_seconds,
    })
}

fn transition(transition: &Follow) -> Value {
    json!({
        "from": transition.from,
        "to": transition.to,
        "count": transition.count,
        "meanGapSeconds": transition.mean_gap_seconds,
    })
}

fn playbook(shelved: &Shelved) -> Value {
    let limits: Map<String, Value> = shelved
        .book
        .iter()
        .flat_map(|book| book.policy.iter())
        .map(|(key, value)| (key.limit().name.to_owned(), json!(value)))
        .collect();
    let book = shelved.book.as_ref();
    json!({
        "name": shelved.name,
        "default": shelved.default,
        "problem": shelved.problem,
        "policy": limits,
        "drive": {
            "agents": book.and_then(|book| book.agents),
            "runs": book.and_then(|book| book.runs),
            "checkSeconds": book.and_then(|book| book.check_seconds),
            "model": book.and_then(|book| book.model.clone()),
        },
        "roles": book
            .iter()
            .flat_map(|book| book.roles.iter())
            .map(|(name, _)| name.clone())
            .collect::<Vec<String>>(),
    })
}
