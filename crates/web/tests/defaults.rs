mod common;

use std::error::Error;
use std::fs;

use common::{answer, door, post, project, text};
use hypha_web::{DRIVE_DEFAULT, LOOK, OPEN, respond};
use serde_json::json;

#[test]
fn the_default_scheduler_setup_is_answered_and_a_project_opened_without_a_command_takes_it()
-> Result<(), Box<dyn Error>> {
    let folder = project("mine-web")?;
    let door = door(&folder);
    let none = answer(&respond(&post(DRIVE_DEFAULT, &json!({})), &door))?;
    assert_eq!(none, json!({ "default": null }));
    fs::write(folder.join("drive.txt"), "command = agent {file}\nagents = 2\n")?;
    let found = answer(&respond(&post(DRIVE_DEFAULT, &json!({})), &door))?;
    assert_eq!(
        found,
        json!({ "default": {
            "command": "agent {file}",
            "model": null,
            "agents": 2,
            "runs": null,
            "checkSeconds": null,
            "text": "command agent {file}, 2 agents at once",
        } })
    );
    let opened = answer(&respond(&post(OPEN, &json!({ "folder": folder })), &door))?;
    assert_eq!(
        text(&opened, "/took"),
        "took your default scheduler setup: command agent {file}, 2 agents at once"
    );
    let seen = answer(&respond(&post(LOOK, &json!({ "folder": folder })), &door))?;
    assert_eq!(text(&seen, "/drive/command"), "agent {file}");
    assert_eq!(seen.pointer("/drive/checkSeconds"), Some(&json!(120)));
    let again = answer(&respond(&post(OPEN, &json!({ "folder": folder })), &door))?;
    assert_eq!(text(&again, "/took"), "");
    Ok(())
}

#[test]
fn a_broken_default_is_refused_with_the_fix_and_a_project_still_opens() -> Result<(), Box<dyn Error>> {
    let folder = project("mine-web-broken")?;
    let door = door(&folder);
    fs::write(folder.join("drive.txt"), "agents = many\n")?;
    let refused = respond(&post(DRIVE_DEFAULT, &json!({})), &door);
    assert_eq!(refused.status, 422);
    assert!(text(&answer(&refused)?, "/error").contains("hypha drive --save-default"));
    let opened = answer(&respond(&post(OPEN, &json!({ "folder": folder })), &door))?;
    assert!(
        text(&opened, "/took").starts_with("your default scheduler setup was not taken: drive.txt line 1"),
        "{opened}"
    );
    Ok(())
}
