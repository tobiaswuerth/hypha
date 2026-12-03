mod common;

use std::error::Error;
use std::fs;

use common::{hypha, said};
use hypha_testkit::fresh;

#[test]
fn the_version_is_that_of_the_workspace() -> Result<(), Box<dyn Error>> {
    let folder = fresh!("version")?;
    let expected = format!("hypha {}\n", env!("CARGO_PKG_VERSION"));
    assert_eq!(
        said(&hypha(&folder, None).arg("--version").output()?),
        (true, expected, String::new())
    );
    Ok(())
}

#[test]
fn init_creates_the_store_and_says_how_to_set_up_the_agents() -> Result<(), Box<dyn Error>> {
    let folder = fresh!("commands")?;
    let (created, told, _) = said(&hypha(&folder, None).arg("init").output()?);
    assert!(created);
    assert!(folder.join(".hypha").join("store.db").is_file());
    let (first, _) = told.split_once('\n').ok_or("init said nothing")?;
    let named = first
        .strip_prefix("created the project in ")
        .ok_or("init named no folder")?;
    assert_eq!(fs::canonicalize(named)?, fs::canonicalize(&folder)?);
    assert!(told.contains("\n  command  hypha\n  args     mcp\n"));
    assert!(told.contains("\nAGENTS.md  created with the Hypha section every agent reads\n"));
    assert!(told.ends_with("acts under a nickname such as amber-fox-7k2q.\n"));
    let agents = fs::read_to_string(folder.join("AGENTS.md"))?;
    assert!(agents.contains("Work on nothing you have not claimed."));
    Ok(())
}

#[test]
fn the_guard_refuses_with_exit_code_two_and_lets_an_unnamed_caller_pass() -> Result<(), Box<dyn Error>> {
    let folder = fresh!("guard")?;
    assert!(hypha(&folder, None).arg("init").output()?.status.success());
    let refused = hypha(&folder, Some("a")).arg("guard").output()?;
    assert_eq!(refused.status.code(), Some(2));
    assert_eq!(
        said(&refused),
        (
            false,
            String::new(),
            "error: a holds no claimed task: take one with hypha next --claim before you edit [refused]\n".to_owned()
        )
    );
    let passed = (true, String::new(), String::new());
    assert_eq!(said(&hypha(&folder, None).arg("guard").output()?), passed);
    assert_eq!(
        said(&hypha(&folder, Some("a")).args(["guard", "--stop"]).output()?),
        passed
    );
    Ok(())
}

#[test]
fn orient_acts_as_the_human_without_a_name_and_tells_an_agent_the_news() -> Result<(), Box<dyn Error>> {
    let folder = fresh!("orient")?;
    assert!(hypha(&folder, None).arg("init").output()?.status.success());
    let (oriented, briefing, _) = said(&hypha(&folder, None).arg("orient").output()?);
    assert!(oriented);
    assert!(briefing.contains("YOU        human, HYPHA_AGENT not set: an agent sets HYPHA_AGENT=<its name>; you set"));
    assert!(!briefing.contains("SINCE YOUR LAST CALL"));
    let (oriented, briefing, _) = said(&hypha(&folder, Some("a")).arg("orient").output()?);
    assert!(oriented);
    assert!(briefing.contains("YOU        agent a\n"));
    assert!(briefing.contains("SINCE YOUR LAST CALL  first call of a"));
    Ok(())
}

#[test]
fn the_human_adds_and_hints_and_an_agent_finds_and_hears_it() -> Result<(), Box<dyn Error>> {
    let folder = fresh!("knowledge")?;
    assert!(hypha(&folder, None).arg("init").output()?.status.success());
    assert!(hypha(&folder, Some("a")).arg("orient").output()?.status.success());
    let task = [
        "add",
        "task",
        "Parse tables",
        "--criterion",
        "every sample table parses",
        "--tags",
        "pdf",
        "--tags",
        "tables",
        "--priority",
        "1",
    ];
    let (added, told, _) = said(&hypha(&folder, None).args(task).output()?);
    assert!(added);
    let id = told
        .strip_prefix("added ")
        .and_then(|rest| rest.split_whitespace().next())
        .ok_or("no id in the answer")?;
    assert!(!told.contains("SINCE YOUR LAST CALL"));
    let (hinted, sent, _) = said(
        &hypha(&folder, None)
            .args(["hint", "Parse first", "--to", "a"])
            .output()?,
    );
    assert!(hinted);
    assert!(sent.contains("\nto a\n"));
    let (found, listed, _) = said(
        &hypha(&folder, Some("a"))
            .args(["find", "pars", "--kind", "task"])
            .output()?,
    );
    assert!(found);
    assert!(listed.starts_with(&format!("found 1 node\n{id} task open \"Parse tables\"\n")));
    assert!(listed.contains("! h-"));
    let (shown, read, _) = said(&hypha(&folder, None).args(["show", id]).output()?);
    assert!(shown);
    assert!(read.starts_with(&format!(
        "{id} task open v1 p1 \"Parse tables\"\ntags       pdf, tables\n"
    )));
    Ok(())
}

#[test]
fn a_failure_goes_to_the_error_stream_and_fails_the_command() -> Result<(), Box<dyn Error>> {
    let folder = fresh!("failure")?;
    let output = hypha(&folder, None).arg("orient").output()?;
    assert_eq!(output.status.code(), Some(1));
    let (oriented, told, complained) = said(&output);
    assert!(!oriented);
    assert_eq!(told, "");
    assert!(complained.starts_with("error: no project in "));
    assert!(complained.ends_with("[missing]\n"));
    Ok(())
}
