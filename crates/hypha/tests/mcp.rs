mod clients;
mod common;
mod hearing;

use std::error::Error;
use std::path::Path;

use clients::{Client, ask, call, connect_as, greet, init, leave, text};
use common::{hypha, said};
use hypha_app::{INSTRUCTIONS, VERBS};
use hypha_mcp::tool;
use hypha_testkit::fresh;
use serde_json::{Value, json};

fn connect(folder: &Path, agent: Option<&str>) -> Result<Client, Box<dyn Error>> {
    connect_as(folder, agent, None)
}

fn aimed(folder: &Path) -> Result<String, Box<dyn Error>> {
    let (made, told, complained) = said(
        &hypha(folder, None)
            .args([
                "add",
                "goal",
                "Ship the importer",
                "--criterion",
                "the importer is released",
            ])
            .output()?,
    );
    assert!(made, "{complained}");
    let id = told
        .strip_prefix("added ")
        .and_then(|rest| rest.split_whitespace().next())
        .ok_or("add named no id")?;
    Ok(id.to_owned())
}

#[test]
fn the_server_names_itself_and_lists_the_agents_verbs_with_their_schemas() -> Result<(), Box<dyn Error>> {
    let mut client = connect(&fresh!("listing")?, Some("a"))?;
    let greeted = greet(&mut client)?;
    assert!(greeted.pointer("/capabilities/tools").is_some_and(Value::is_object));
    assert_eq!(text(&greeted, "/serverInfo/name"), Some("hypha"));
    assert_eq!(text(&greeted, "/serverInfo/version"), Some(env!("CARGO_PKG_VERSION")));
    assert_eq!(text(&greeted, "/instructions"), Some(INSTRUCTIONS));
    let listed = ask(&mut client, "tools/list", &json!({}))?;
    let tools: Vec<(&str, &str, &Value)> = listed
        .get("tools")
        .and_then(Value::as_array)
        .ok_or("no list of tools")?
        .iter()
        .filter_map(|tool| {
            Some((
                text(tool, "/name")?,
                text(tool, "/description")?,
                tool.get("inputSchema")?,
            ))
        })
        .collect();
    let schemas: Vec<Value> = VERBS
        .iter()
        .filter(|verb| verb.agents)
        .map(|verb| serde_json::to_value(&*tool(verb).input_schema))
        .collect::<Result<_, _>>()?;
    let verbs: Vec<(&str, &str, &Value)> = VERBS
        .iter()
        .filter(|verb| verb.agents)
        .zip(&schemas)
        .map(|(verb, schema)| (verb.name, verb.summary, schema))
        .collect();
    assert_eq!(tools, verbs);
    assert_eq!(leave(client)?, (true, String::new()));
    Ok(())
}

#[test]
fn orient_fails_without_a_project_and_briefs_the_agent_once_there_is_one() -> Result<(), Box<dyn Error>> {
    let folder = fresh!("calling")?;
    let mut client = connect(&folder, Some("a"))?;
    greet(&mut client)?;
    let (failed, refused) = call(&mut client, "orient", &json!({}))?;
    assert!(failed);
    assert!(refused.starts_with("error: no project in "));
    assert!(refused.ends_with("[missing]"));
    assert!(init(&folder)?);
    let (failed, briefed) = call(&mut client, "orient", &json!({}))?;
    assert!(!failed);
    assert!(briefed.contains("YOU        agent a\n"));
    assert!(briefed.contains("SINCE YOUR LAST CALL  first call of a"));
    assert_eq!(leave(client)?, (true, String::new()));
    Ok(())
}

#[test]
fn a_tool_takes_each_form_of_argument_and_shows_what_it_wrote() -> Result<(), Box<dyn Error>> {
    let folder = fresh!("forms")?;
    assert!(init(&folder)?);
    let goal = aimed(&folder)?;
    let mut client = connect(&folder, Some("a"))?;
    greet(&mut client)?;
    let typed = json!({
        "kind": "task",
        "title": "Parse tables",
        "criterion": "every sample table parses",
        "area": "ingest",
        "tags": ["pdf", "tables"],
        "priority": 1,
        "distinct": true,
        "body": null,
        "parent": goal,
    });
    let (failed, added) = call(&mut client, "add", &typed)?;
    assert!(!failed, "{added}");
    let id = added
        .strip_prefix("added ")
        .and_then(|rest| rest.split_whitespace().next())
        .ok_or("no id in the answer")?
        .to_owned();
    let spelled = json!({
        "kind": "task", "title": "Parse cells", "criterion": "cells parse", "priority": "3", "distinct": "true",
        "tags": "cells", "parent": goal,
    });
    let (failed, again) = call(&mut client, "add", &spelled)?;
    assert!(!failed, "{again}");
    assert!(again.contains(" v1 p3 \"Parse cells\""));
    let (failed, shown) = call(&mut client, "show", &json!({"id": id}))?;
    assert!(!failed, "{shown}");
    let expected =
        format!("{id} task open v1 p1 \"Parse tables\"\narea       ingest\ntags       pdf, tables\nby         a");
    assert!(shown.starts_with(&expected), "{shown}");
    assert_eq!(leave(client)?, (true, String::new()));
    Ok(())
}

#[test]
fn an_unknown_tool_or_argument_is_an_error_result_that_names_the_fix() -> Result<(), Box<dyn Error>> {
    let folder = fresh!("refusing")?;
    assert!(init(&folder)?);
    let mut client = connect(&folder, Some("a"))?;
    greet(&mut client)?;
    let refusals = [
        (
            "init",
            json!({}),
            "error: no tool init: call one of orient, next, show, find, add, update, checkpoint, conclude, review \
             [argument]",
        ),
        (
            "orient",
            json!({"area": "x"}),
            "error: orient has no parameter area: orient takes none, so leave it out [argument]",
        ),
        (
            "orient",
            json!({"area": {"a": 1}}),
            "error: area is {\"a\":1}, which no parameter takes: pass a string, a whole number, true or false, or \
             a list of strings [argument]",
        ),
        (
            "add",
            json!({"kind": "task", "title": "Parse", "tags": ["pdf", 1]}),
            "error: tags is [\"pdf\",1], which no parameter takes: pass a string, a whole number, true or false, or \
             a list of strings [argument]",
        ),
        (
            "add",
            json!({"kind": "task", "title": "Parse", "priority": "high"}),
            "error: priority takes a whole number, not \"high\": 1 (high) to 3 (low); 2 unless given \
             [argument]",
        ),
        (
            "next",
            json!({"claim": 1}),
            "error: claim takes true or false, not 1: take the best ready task; when none is ready, take the \
             planning lease and plan what comes next [argument]",
        ),
        (
            "add",
            json!({"kind": "gizmo", "title": "Parse"}),
            "error: kind takes one of goal, task, question, hypothesis, finding, decision, hint, summary, not \
             \"gizmo\": what the node is [argument]",
        ),
    ];
    for (name, arguments, expected) in refusals {
        assert_eq!(call(&mut client, name, &arguments)?, (true, expected.to_owned()));
    }
    assert_eq!(leave(client)?, (true, String::new()));
    Ok(())
}

#[test]
fn an_unnamed_server_acts_under_a_nickname() -> Result<(), Box<dyn Error>> {
    let folder = fresh!("nickname")?;
    assert!(init(&folder)?);
    let mut client = connect(&folder, None)?;
    greet(&mut client)?;
    let (failed, briefed) = call(&mut client, "orient", &json!({}))?;
    assert!(!failed);
    assert!(briefed.contains("YOU        unnamed, acting as "));
    assert!(!briefed.contains("acting as human"));
    assert_eq!(leave(client)?, (true, String::new()));
    Ok(())
}

#[test]
fn a_client_that_leaves_before_greeting_fails_the_command() -> Result<(), Box<dyn Error>> {
    let (served, complained) = leave(connect(&fresh!("leaving")?, Some("a"))?)?;
    assert!(!served);
    assert!(complained.starts_with("error: the MCP session ended early: "));
    assert!(complained.ends_with("[protocol]\n"));
    Ok(())
}

#[test]
fn a_claim_made_through_the_server_holds_for_the_lease_of_the_server() -> Result<(), Box<dyn Error>> {
    let folder = fresh!("leasing")?;
    assert!(init(&folder)?);
    let goal = aimed(&folder)?;
    let mut client = connect(&folder, Some("a"))?;
    greet(&mut client)?;
    let parse =
        json!({"kind": "task", "title": "Parse tables", "criterion": "every sample table parses", "parent": goal});
    let (failed, added) = call(&mut client, "add", &parse)?;
    assert!(!failed, "{added}");
    let (failed, claimed) = call(&mut client, "next", &json!({"claim": true}))?;
    assert!(!failed, "{claimed}");
    assert_eq!(leave(client)?, (true, String::new()));
    let id = claimed
        .strip_prefix("claimed ")
        .and_then(|rest| rest.split_whitespace().next())
        .ok_or("no id in the answer")?;
    let (_, shown, _) = said(&hypha(&folder, None).args(["show", id]).output()?);
    let lease = ["15 min left", "14 min left"].map(|left| format!("\nclaimed    by a · {left} · fence 1\n"));
    assert!(lease.iter().any(|line| shown.contains(line.as_str())), "{shown}");
    Ok(())
}

#[test]
fn a_server_that_ended_leaves_no_warning_for_the_next_one_of_its_agent() -> Result<(), Box<dyn Error>> {
    let folder = fresh!("restarting")?;
    assert!(init(&folder)?);
    let mut first = connect(&folder, Some("a"))?;
    greet(&mut first)?;
    let (failed, reviewed) = call(&mut first, "review", &json!({}))?;
    assert!(
        !failed && reviewed.contains("SINCE YOUR LAST CALL  first call of a"),
        "{reviewed}"
    );
    assert_eq!(leave(first)?, (true, String::new()));
    let mut restarted = connect(&folder, Some("a"))?;
    greet(&mut restarted)?;
    let (failed, reviewed) = call(&mut restarted, "review", &json!({}))?;
    assert!(!failed && !reviewed.contains("another process"), "{reviewed}");
    let mut beside = connect(&folder, Some("a"))?;
    greet(&mut beside)?;
    let (failed, reviewed) = call(&mut beside, "review", &json!({}))?;
    assert!(
        !failed && reviewed.contains("! another process also acts as a"),
        "{reviewed}"
    );
    assert_eq!(leave(beside)?, (true, String::new()));
    assert_eq!(leave(restarted)?, (true, String::new()));
    Ok(())
}
