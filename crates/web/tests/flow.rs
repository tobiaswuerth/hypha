mod common;

use std::error::Error;
use std::fs;
use std::path::PathBuf;

use common::{NOW, answer, door, post, project, text};
use hypha_app::{CLI_LEASE_SECONDS, Setting, flowing};
use hypha_domain::history::history;
use hypha_domain::playbook::{Playbook, Shelved};
use hypha_domain::policy::Key;
use hypha_domain::values::Job;
use hypha_web::{DO, FLOW, LOOK, flowed as written, respond};
use serde_json::{Value, json};

fn flowed(folder: &std::path::Path) -> Result<Value, Box<dyn Error>> {
    let reply = respond(&post(FLOW, &json!({ "folder": folder })), &door(folder));
    assert_eq!(reply.status, 200, "{}", reply.body);
    answer(&reply)
}

fn limits<'value>(owner: &'value Value, key: &str) -> Vec<&'value Value> {
    owner
        .get("limits")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter(|bound| bound.get("key").and_then(Value::as_str) == Some(key))
        .collect()
}

fn valued(seen: &Value, id: &str, key: &str) -> Option<Value> {
    let found = node(seen, id).ok()?;
    limits(found, key).first()?.get("value").cloned()
}

fn node<'value>(seen: &'value Value, id: &str) -> Result<&'value Value, Box<dyn Error>> {
    let nodes = seen
        .pointer("/flow/nodes")
        .and_then(Value::as_array)
        .ok_or("no nodes")?;
    nodes
        .iter()
        .find(|node| node.get("id").and_then(Value::as_str) == Some(id))
        .ok_or_else(|| format!("no node {id}").into())
}

#[test]
fn the_flow_route_answers_the_flow_the_stats_the_policy_the_drive_and_the_playbooks() -> Result<(), Box<dyn Error>> {
    let folder = project("flow-route")?;
    let seen = answer(&respond(&post(FLOW, &json!({ "folder": folder })), &door(&folder)))?;
    let keys: Vec<&str> = seen
        .as_object()
        .ok_or("no object")?
        .keys()
        .map(String::as_str)
        .collect();
    assert_eq!(keys, ["drive", "flow", "playbooks", "policy", "stats"]);
    assert_eq!(seen.get("playbooks"), Some(&json!([])));
    assert_eq!(
        seen.get("drive"),
        Some(&json!({ "on": false, "agents": 1, "runs": 30, "spent": 0, "checkSeconds": 120, "model": "" }))
    );
    assert_eq!(seen.pointer("/stats/jobs"), Some(&json!(0)));
    assert_eq!(seen.pointer("/stats/transitions"), Some(&json!([])));
    assert_eq!(
        seen.pointer("/stats/roles/0"),
        Some(&json!({
            "role": "plan", "runs": 0, "live": 0, "endings": [], "meanSeconds": 0, "medianSeconds": 0
        }))
    );
    let policy = seen.get("policy").and_then(Value::as_array).ok_or("no policy")?;
    assert_eq!(policy.len(), 13);
    assert_eq!(
        policy.first(),
        Some(&json!({
            "key": "reviews", "value": 2, "default": 2, "unit": "count",
            "meaning": "review runs a finding gets before it is left to you", "least": 0, "most": 10
        }))
    );
    let look = respond(&post(LOOK, &json!({ "folder": folder })), &door(&folder));
    assert_eq!(answer(&look)?.get("policy"), seen.get("policy"));
    Ok(())
}

#[test]
fn a_node_names_its_kind_its_lines_and_its_limits_and_an_edge_its_order() -> Result<(), Box<dyn Error>> {
    let folder = project("flow-nodes")?;
    let seen = flowed(&folder)?;
    let reviewing = node(&seen, "state:unreviewed")?;
    assert_eq!(text(reviewing, "/kind"), "state");
    assert_eq!(text(reviewing, "/label"), "A finding awaits review");
    assert_eq!(
        limits(reviewing, "reviews"),
        [&json!({
            "key": "reviews", "value": 2, "unit": "count", "source": "policy", "editable": true,
            "least": 0, "most": 10, "meaning": "review runs a finding gets before it is left to you"
        })]
    );
    let beat = node(&seen, "state:beat")?;
    assert_eq!(
        limits(beat, "beat"),
        [&json!({
            "key": "beat", "value": 3, "unit": "seconds", "source": "fixed", "editable": false,
            "least": 3, "most": 3,
            "meaning": "time between two looks of the scheduler at the projects, set when hypha serve starts with \
                        --every; 0 when no scheduler runs"
        })]
    );
    let work = node(&seen, "role:work")?;
    assert_eq!(limits(work, "minutes").len(), 1);
    assert_eq!(text(work, "/detail/0"), "Does one ready task and leaves its result");
    let edges = seen
        .pointer("/flow/edges")
        .and_then(Value::as_array)
        .ok_or("no edges")?;
    let called = edges
        .iter()
        .find(|edge| {
            edge.get("from") == Some(&json!("state:unreviewed")) && edge.get("to") == Some(&json!("role:review"))
        })
        .ok_or("no edge")?;
    assert_eq!(called.get("order"), Some(&json!(2)));
    assert_eq!(
        text(called, "/label"),
        "checks the findings of the settled task, or a node marked for review"
    );
    assert_eq!(limits(called, "reviews").len(), 1);
    Ok(())
}

#[test]
fn what_the_page_edits_through_do_shows_in_the_next_flow() -> Result<(), Box<dyn Error>> {
    let folder = project("flow-edit")?;
    let doing = |verb: &str, arguments: Value| {
        let body = json!({ "folder": folder, "verb": verb, "arguments": arguments });
        respond(&post(DO, &body), &door(&folder)).status
    };
    assert_eq!(doing("policy", json!({ "set": ["reviews=6"] })), 200);
    assert_eq!(doing("drive", json!({ "agents": 3, "check-seconds": 90 })), 200);
    let seen = flowed(&folder)?;
    assert_eq!(valued(&seen, "state:unreviewed", "reviews"), Some(json!(6)));
    assert_eq!(valued(&seen, "rest:crowded", "agents"), Some(json!(3)));
    assert_eq!(valued(&seen, "state:check", "check_seconds"), Some(json!(90)));
    assert_eq!(seen.pointer("/drive/agents"), Some(&json!(3)));
    Ok(())
}

#[test]
fn the_playbooks_are_listed_with_what_they_hold_and_a_broken_one_says_what_is_wrong() -> Result<(), Box<dyn Error>> {
    let folder = project("flow-books")?;
    let doing = |verb: &str, arguments: Value| {
        let body = json!({ "folder": folder, "verb": verb, "arguments": arguments });
        respond(&post(DO, &body), &door(&folder)).status
    };
    assert_eq!(doing("policy", json!({ "set": ["tasks=5"] })), 200);
    assert_eq!(doing("drive", json!({ "agents": 2 })), 200);
    assert_eq!(doing("playbook", json!({ "export": "fast" })), 200);
    assert_eq!(doing("playbook", json!({ "default": "fast" })), 200);
    fs::write(folder.join("playbooks").join("odd.txt"), "[drive]\nagents = 99\n")?;
    let seen = flowed(&folder)?;
    let books = seen.get("playbooks").and_then(Value::as_array).ok_or("no playbooks")?;
    assert_eq!(books.len(), 2);
    let fast = books.first().ok_or("no fast")?;
    assert_eq!(text(fast, "/name"), "fast");
    assert_eq!(fast.get("default"), Some(&json!(true)));
    assert_eq!(fast.pointer("/policy/tasks"), Some(&json!(5)));
    assert_eq!(fast.pointer("/policy/reviews"), Some(&json!(2)));
    assert_eq!(
        fast.get("drive"),
        Some(&json!({ "agents": 2, "runs": 30, "checkSeconds": 120, "model": "" }))
    );
    assert_eq!(fast.get("roles"), Some(&json!([])));
    assert_eq!(text(fast, "/problem"), "");
    let odd = books.get(1).ok_or("no odd")?;
    assert_eq!(odd.get("default"), Some(&json!(false)));
    assert_eq!(odd.get("policy"), Some(&json!({})));
    assert_eq!(
        odd.get("drive"),
        Some(&json!({ "agents": null, "runs": null, "checkSeconds": null, "model": null }))
    );
    assert_eq!(
        text(odd, "/problem"),
        "playbook odd line 2: agents = 99 is not allowed: write a whole number from 1 to 16"
    );
    Ok(())
}

#[test]
fn a_playbook_is_saved_and_applied_through_do_beside_the_registry_file() -> Result<(), Box<dyn Error>> {
    let folder = project("flow-do")?;
    let doing = |verb: &str, arguments: Value| {
        let body = json!({ "folder": folder, "verb": verb, "arguments": arguments });
        answer(&respond(&post(DO, &body), &door(&folder)))
    };
    let saved = doing("playbook", json!({ "export": "mine" }))?;
    assert!(text(&saved, "/text").starts_with("saved this project's setup as playbook mine: 13 limits"));
    assert!(folder.join("playbooks").join("mine.txt").is_file());
    let applied = doing("playbook", json!({ "apply": "mine" }))?;
    assert!(text(&applied, "/text").starts_with("applied playbook mine: 13 limits"));
    let refused = doing("playbook", json!({ "apply": "gone" }))?;
    assert!(text(&refused, "/error").starts_with("no playbook gone: "));
    assert_eq!(NOW, 100_000);
    Ok(())
}

#[test]
fn a_folder_without_a_project_is_refused_and_a_call_needs_its_token() -> Result<(), Box<dyn Error>> {
    let folder = hypha_testkit::fresh!("flow-nowhere")?;
    let reply = respond(&post(FLOW, &json!({ "folder": folder })), &door(&folder));
    assert_eq!(reply.status, 422);
    assert_eq!(text(&answer(&reply)?, "/code"), "missing");
    let relative = respond(&post(FLOW, &json!({ "folder": "here" })), &door(&folder));
    assert_eq!(relative.status, 422);
    let mut asked = post(FLOW, &json!({ "folder": folder }));
    asked.token = None;
    assert_eq!(respond(&asked, &door(&folder)).status, 401);
    Ok(())
}

#[test]
fn history_and_the_roles_of_a_playbook_are_written_with_all_their_fields() -> Result<(), Box<dyn Error>> {
    let folder = project("flow-direct")?;
    let setting = Setting {
        directory: folder,
        agent: None,
        role: None,
        lease: CLI_LEASE_SECONDS,
        run_end: None,
        home: PathBuf::new(),
    };
    let mut seen = flowing(&setting, NOW, 3)?;
    let job = |n: i64, role: &str, started: i64, ended: i64, result: &str| Job {
        n,
        ended_at: ended,
        result: result.to_owned(),
        ..Job::new("a", role, "", started)
    };
    seen.stats = history(
        &[
            job(1, "plan", 100, 130, "planned"),
            job(2, "work", 140, 200, "concluded"),
        ],
        &[],
    );
    seen.playbooks = vec![Shelved {
        name: "mine".to_owned(),
        default: false,
        problem: String::new(),
        book: Some(Playbook {
            policy: vec![(Key::Reviews, 4)],
            roles: vec![("work".to_owned(), "Go.\n".to_owned())],
            ..Playbook::default()
        }),
    }];
    let shown = written(&seen);
    assert_eq!(shown.pointer("/stats/jobs"), Some(&json!(2)));
    assert_eq!(
        shown.pointer("/stats/roles/1"),
        Some(&json!({
            "role": "work", "runs": 1, "live": 0, "endings": [{ "result": "concluded", "count": 1 }],
            "meanSeconds": 60, "medianSeconds": 60
        }))
    );
    assert_eq!(
        shown.pointer("/stats/transitions"),
        Some(&json!([{ "from": "plan", "to": "work", "count": 1, "meanGapSeconds": 10 }]))
    );
    assert_eq!(shown.pointer("/playbooks/0/roles"), Some(&json!(["work"])));
    assert_eq!(shown.pointer("/playbooks/0/policy"), Some(&json!({ "reviews": 4 })));
    Ok(())
}
