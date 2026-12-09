mod clients;
mod common;
mod hearing;

use std::error::Error;

use clients::{ask, call, connect_as, greet, init, leave, text};
use common::{hypha, said};
use hypha_app::BRIEFED;
use hypha_testkit::fresh;
use serde_json::{Value, json};

fn names(listed: &Value) -> Vec<&str> {
    listed
        .get("tools")
        .and_then(Value::as_array)
        .map_or_else(Vec::new, |tools| {
            tools.iter().filter_map(|tool| text(tool, "/name")).collect()
        })
}

#[test]
fn a_server_in_a_role_offers_only_its_tools_and_is_briefed() -> Result<(), Box<dyn Error>> {
    let folder = fresh!("roles-listing")?;
    assert!(init(&folder)?);
    for (role, offered) in [
        ("work", ["show", "find", "add", "conclude"].as_slice()),
        ("review", ["show", "find", "update"].as_slice()),
    ] {
        let mut client = connect_as(&folder, Some("a"), Some(role))?;
        let greeted = greet(&mut client)?;
        assert_eq!(text(&greeted, "/instructions"), Some(BRIEFED), "{role}");
        let listed = ask(&mut client, "tools/list", &json!({}))?;
        assert_eq!(names(&listed), offered, "{role}");
        assert_eq!(leave(client)?, (true, String::new()));
    }
    Ok(())
}

#[test]
fn a_server_in_a_role_refuses_a_tool_outside_it_and_acts_as_its_agent() -> Result<(), Box<dyn Error>> {
    let folder = fresh!("roles-calling")?;
    assert!(init(&folder)?);
    let mut client = connect_as(&folder, Some("a"), Some("plan"))?;
    greet(&mut client)?;
    let (failed, refused) = call(&mut client, "conclude", &json!({"nothing": "nothing was tried"}))?;
    assert!(failed);
    assert_eq!(
        refused,
        "error: no tool conclude: call one of show, find, add, update [argument]"
    );
    let goal = json!({"kind": "goal", "title": "Cut the import time", "criterion": "an import takes under 2 s"});
    let (failed, refused) = call(&mut client, "add", &goal)?;
    assert!(failed);
    assert!(
        refused.starts_with(
            "error: a goal an agent adds is part of a goal the human set: add --parent <goal>, or --parent <task> for \
             a part of a task; hypha find --kind goal lists the goals [refused]\nSINCE YOUR LAST CALL"
        ),
        "{refused}"
    );
    let (made, told, complained) = said(
        &hypha(&folder, None)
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
    let whole = told
        .strip_prefix("added ")
        .and_then(|rest| rest.split_whitespace().next())
        .ok_or("add named no id")?;
    let placed = json!({"kind": "goal", "title": "Cut the import time", "criterion": "an import takes under 2 s",
        "parent": whole});
    let (failed, added) = call(&mut client, "add", &placed)?;
    assert!(!failed, "{added}");
    assert_eq!(leave(client)?, (true, String::new()));
    let (_, found, _) = said(&hypha(&folder, None).args(["find", "--kind", "goal"]).output()?);
    assert!(found.contains("Cut the import time"), "{found}");
    Ok(())
}

#[test]
fn a_server_in_a_role_that_does_not_exist_ends_and_names_it() -> Result<(), Box<dyn Error>> {
    let folder = fresh!("roles-unknown-server")?;
    assert!(init(&folder)?);
    let (served, complained) = leave(connect_as(&folder, Some("a"), Some("gardener"))?)?;
    assert!(!served);
    assert!(
        complained.starts_with("error: HYPHA_ROLE names gardener, which is no role: "),
        "{complained}"
    );
    Ok(())
}

#[test]
fn a_server_in_a_role_without_a_project_ends_and_says_so() -> Result<(), Box<dyn Error>> {
    let (served, complained) = leave(connect_as(&fresh!("roles-bare")?, Some("a"), Some("work"))?)?;
    assert!(!served);
    assert!(complained.starts_with("error: no project in "), "{complained}");
    Ok(())
}
