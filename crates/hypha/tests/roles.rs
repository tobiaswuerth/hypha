mod common;
mod projects;

use std::error::Error;
use std::fs;
use std::process::Command;

use common::{hypha, said};
use projects::{goal, step};

const HYPHA: &str = env!("CARGO_BIN_EXE_hypha");
const ROLE: &str = "HYPHA_ROLE";

const ROLES: [(&str, &str); 6] = [
    ("work", "show, find, add, conclude"),
    ("plan", "show, find, add, update"),
    ("rethink", "show, find, add, update"),
    ("review", "show, find, update"),
    ("tidy", "show, find, add, update"),
    ("decide", "show, find, add, update"),
];

fn in_role(folder: &std::path::Path, role: &str) -> Command {
    let mut command = hypha(folder, Some("a"));
    command.env(ROLE, role);
    command
}

#[test]
fn a_run_may_call_only_the_actions_of_its_role() -> Result<(), Box<dyn Error>> {
    let (folder, goal) = goal("roles-actions")?;
    let task = step(&folder, &goal)?;
    for (role, actions) in ROLES {
        let refused = in_role(&folder, role).arg("orient").output()?;
        assert_eq!(refused.status.code(), Some(2), "{role}");
        let (_, told, complained) = said(&refused);
        assert_eq!(told, "");
        let expected =
            format!("error: the {role} role cannot call hypha orient: this run may call {actions} [refused]\n");
        assert_eq!(complained, expected);
    }
    let (found, seen, complained) = said(&in_role(&folder, "work").args(["show", &goal]).output()?);
    assert!(found, "{complained}");
    assert!(seen.starts_with(&format!("{goal} goal open ")), "{seen}");
    let (updated, _, complained) = said(
        &in_role(&folder, "work")
            .args(["update", &task, "--status", "dropped"])
            .output()?,
    );
    assert!(!updated);
    assert!(
        complained.contains("the work role cannot call hypha update"),
        "{complained}"
    );
    assert!(projects::shown(&folder, &task)?.starts_with(&format!("{task} task open ")));
    Ok(())
}

#[test]
fn a_verb_for_the_human_alone_is_refused_in_every_role() -> Result<(), Box<dyn Error>> {
    let (folder, _) = goal("roles-human")?;
    for (role, actions) in ROLES {
        let (drove, _, complained) = said(&in_role(&folder, role).arg("drive").output()?);
        assert!(!drove);
        assert!(
            complained.contains(&format!(
                "the {role} role cannot call hypha drive: this run may call {actions}"
            )),
            "{complained}"
        );
    }
    Ok(())
}

#[test]
fn a_run_cannot_serve_or_work() -> Result<(), Box<dyn Error>> {
    let (folder, _) = goal("roles-nested")?;
    for command in ["serve", "work"] {
        let mut nested = in_role(&folder, "work");
        nested.arg(command);
        if command == "work" {
            nested.arg("b");
        }
        let output = nested.output()?;
        assert_eq!(output.status.code(), Some(2), "{command}");
        let (_, told, complained) = said(&output);
        assert_eq!(told, "");
        let expected = format!(
            "error: this is a run of the work role, which cannot call hypha {command}: do what your brief says, and \
             end as it says [refused]\n"
        );
        assert_eq!(complained, expected);
    }
    Ok(())
}

#[test]
fn a_role_that_does_not_exist_is_named() -> Result<(), Box<dyn Error>> {
    let (folder, _) = goal("roles-unknown")?;
    let (shown, _, complained) = said(&in_role(&folder, "gardener").args(["show", "x"]).output()?);
    assert!(!shown);
    assert!(complained.contains("gardener"), "{complained}");
    Ok(())
}

#[test]
fn the_command_of_a_run_gets_its_name_and_its_role_and_writes_to_the_log() -> Result<(), Box<dyn Error>> {
    let (folder, _) = goal("roles-child")?;
    let (worked, told, complained) = said(
        &hypha(&folder, None)
            .args([
                "work",
                "a",
                "--",
                HYPHA,
                "conclude",
                "--finding",
                "x",
                "--refs",
                "{file}",
            ])
            .output()?,
    );
    assert!(worked, "{complained}");
    assert!(told.contains("\na plans what comes next\n"), "{told}");
    assert!(told.contains("a ended with exit code 2\n"), "{told}");
    let log = fs::read_to_string(folder.join(".hypha").join("runs").join("1.log"))?;
    assert!(
        log.starts_with("error: the plan role cannot call hypha conclude: this run may call show, find, add, update"),
        "{log}"
    );
    Ok(())
}
