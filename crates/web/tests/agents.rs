mod common;

use std::error::Error;
use std::fs;

use common::{NOW, answer, door, launcher, post, project, text};
use hypha_app::{CLI_LEASE_SECONDS, Setting, begin};
use hypha_web::{Door, LAUNCH, LOOK, Launcher, STOPPING, respond};
use serde_json::json;

#[test]
fn launch_opens_a_terminal_that_runs_the_agent_in_the_project() -> Result<(), Box<dyn Error>> {
    let folder = project("launched")?;
    let door = door(&folder);
    let reply = respond(&post(LAUNCH, &json!({ "folder": folder, "name": "a" })), &door);
    assert_eq!(reply.status, 200, "{}", reply.body);
    assert_eq!(
        text(&answer(&reply)?, "/text"),
        "started a in a new terminal: it runs agent until hypha stop a ends it"
    );
    assert_eq!(
        fs::read_to_string(folder.join("launched.txt"))?,
        "term\n/bin/hypha\nrun\na\n--\nagent"
    );
    Ok(())
}

#[test]
fn launch_refuses_a_name_that_cannot_name_an_agent_or_runs_already() -> Result<(), Box<dyn Error>> {
    let folder = project("launch-refused")?;
    let door = door(&folder);
    let unnamed = respond(&post(LAUNCH, &json!({ "folder": folder, "name": "a b" })), &door);
    assert_eq!(
        (unnamed.status, text(&answer(&unnamed)?, "/code").to_owned()),
        (422, "argument".to_owned())
    );
    let setting = Setting {
        directory: folder.clone(),
        agent: None,
        lease: CLI_LEASE_SECONDS,
    };
    begin(&setting, "a", "agent", NOW)?;
    let twice = respond(&post(LAUNCH, &json!({ "folder": folder, "name": "a" })), &door);
    assert_eq!(
        (twice.status, text(&answer(&twice)?, "/code").to_owned()),
        (422, "exists".to_owned())
    );
    assert!(!folder.join("launched.txt").exists());
    Ok(())
}

#[test]
fn launch_without_an_agent_command_says_how_to_give_one() -> Result<(), Box<dyn Error>> {
    let folder = project("launch-commandless")?;
    let door = Door {
        launcher: Launcher {
            command: Vec::new(),
            ..launcher("term {hypha} run {name} -- {command}")
        },
        ..door(&folder)
    };
    let reply = respond(&post(LAUNCH, &json!({ "folder": folder, "name": "a" })), &door);
    let refused = answer(&reply)?;
    assert_eq!((reply.status, text(&refused, "/code")), (422, "missing"));
    assert!(text(&refused, "/error").starts_with("no command starts an agent: set HYPHA_COMMAND"));
    assert!(!folder.join("launched.txt").exists());
    Ok(())
}

#[test]
fn launch_says_how_to_choose_a_terminal_when_none_opens() -> Result<(), Box<dyn Error>> {
    let folder = project("launch-missing")?;
    let door = Door {
        launcher: launcher("missing {hypha} run {name} -- {command}"),
        ..door(&folder)
    };
    let reply = respond(&post(LAUNCH, &json!({ "folder": folder, "name": "a" })), &door);
    let refused = answer(&reply)?;
    assert_eq!((reply.status, text(&refused, "/code")), (422, "protocol"));
    assert_eq!(
        text(&refused, "/error"),
        "the terminal did not open: program not found: set HYPHA_TERMINAL to a command that opens one, with {hypha} \
         run {name} -- {command} in it"
    );
    Ok(())
}

#[test]
fn stopping_asks_a_run_to_end_and_says_when_there_is_none() -> Result<(), Box<dyn Error>> {
    let folder = project("stopping")?;
    let door = door(&folder);
    let setting = Setting {
        directory: folder.clone(),
        agent: None,
        lease: CLI_LEASE_SECONDS,
    };
    begin(&setting, "a", "agent", NOW)?;
    let asked = respond(&post(STOPPING, &json!({ "folder": folder, "name": "a" })), &door);
    assert_eq!(asked.status, 200, "{}", asked.body);
    assert!(text(&answer(&asked)?, "/text").starts_with("asked a's run to stop"));
    let none = respond(&post(STOPPING, &json!({ "folder": folder, "name": "b" })), &door);
    assert_eq!(
        (none.status, text(&answer(&none)?, "/code").to_owned()),
        (422, "missing".to_owned())
    );
    Ok(())
}

#[test]
fn a_look_lists_the_agents_that_run() -> Result<(), Box<dyn Error>> {
    let folder = project("running")?;
    let setting = Setting {
        directory: folder.clone(),
        agent: None,
        lease: CLI_LEASE_SECONDS,
    };
    begin(&setting, "a", "agent --model small", NOW)?;
    let reply = respond(&post(LOOK, &json!({ "folder": folder })), &door(&folder));
    let seen = answer(&reply)?;
    assert_eq!(
        seen.get("runs"),
        Some(&json!([{ "name": "a", "command": "agent --model small", "startedAt": NOW, "stop": false }]))
    );
    Ok(())
}
