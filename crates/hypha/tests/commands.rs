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
fn a_fresh_folder_is_spelled_as_the_system_names_the_working_folder_of_a_command() -> Result<(), Box<dyn Error>> {
    let folder = fresh!("spelled")?;
    let named = if cfg!(unix) {
        fs::canonicalize(&folder)?
    } else {
        folder.clone()
    };
    assert_eq!(named, folder);
    Ok(())
}

#[test]
fn init_creates_the_store_and_says_how_to_start_the_agents() -> Result<(), Box<dyn Error>> {
    let folder = fresh!("commands")?;
    let (created, told, _) = said(&hypha(&folder, None).arg("init").output()?);
    assert!(created);
    assert!(folder.join(".hypha").join("store.db").is_file());
    let (first, _) = told.split_once('\n').ok_or("init said nothing")?;
    let named = first
        .strip_prefix("created the project in ")
        .ok_or("init named no folder")?;
    assert_eq!(fs::canonicalize(named)?, fs::canonicalize(&folder)?);
    assert!(told.contains("\n  hypha serve\n"), "{told}");
    assert!(told.contains("\n  hypha drive --command \""), "{told}");
    assert!(
        told.ends_with("plan, work, review, rethink, tidy or decide.\n"),
        "{told}"
    );
    assert!(!folder.join("AGENTS.md").exists());
    Ok(())
}

#[test]
fn a_command_that_a_rule_refuses_exits_with_two() -> Result<(), Box<dyn Error>> {
    let folder = fresh!("refusal")?;
    assert!(hypha(&folder, None).arg("init").output()?.status.success());
    let refused = hypha(&folder, Some("a"))
        .args(["conclude", "--nothing", "nothing was tried"])
        .output()?;
    assert_eq!(refused.status.code(), Some(2));
    let (_, told, complained) = said(&refused);
    assert_eq!(told, "");
    assert!(
        complained.starts_with(
            "error: you hold no claim: pass --task <id>, or claim a task with hypha next --claim [refused]\n"
        ),
        "{complained}"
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

#[test]
fn a_playbook_saved_in_one_project_is_listed_and_applied_by_the_init_of_the_next() -> Result<(), Box<dyn Error>> {
    let (first, second) = (fresh!("playbook-first")?, fresh!("playbook-second")?);
    assert!(hypha(&first, None).arg("init").output()?.status.success());
    let tuned = hypha(&first, None).args(["policy", "--set", "reviews=5"]).output()?;
    assert!(tuned.status.success());
    let (saved, told, _) = said(&hypha(&first, None).args(["playbook", "--export", "mine"]).output()?);
    assert!(
        saved && told.starts_with("saved this project's setup as playbook mine: 12 limits"),
        "{told}"
    );
    assert!(common::home(&first).join("playbooks").join("mine.txt").is_file());
    let (made, told, _) = said(&hypha(&first, None).args(["playbook", "--default", "mine"]).output()?);
    assert!(made && told.starts_with("playbook mine is now the default"), "{told}");
    let (listed, told, _) = said(&hypha(&first, None).arg("playbook").output()?);
    assert!(listed && told.contains("mine (default) · 12 limits"), "{told}");
    let next = |verb: &str| {
        hypha(&second, None)
            .env("HYPHA_HOME", common::home(&first))
            .arg(verb)
            .output()
    };
    let (created, told, _) = said(&next("init")?);
    assert!(
        created && told.contains("\napplied the default playbook mine: 12 limits"),
        "{told}"
    );
    let (_, shown, _) = said(&next("policy")?);
    assert!(shown.starts_with("POLICY     reviews 5 count"), "{shown}");
    Ok(())
}
