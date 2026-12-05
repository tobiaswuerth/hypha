mod common;
mod projects;

use std::error::Error;
use std::fs;

use common::{hypha, said};
use projects::{goal, shown, step};

const HYPHA: &str = env!("CARGO_BIN_EXE_hypha");

#[test]
fn a_worker_takes_the_ready_task_and_the_conclusion_of_its_command_settles_it() -> Result<(), Box<dyn Error>> {
    let (folder, goal) = goal("work-concludes")?;
    let task = step(&folder, &goal)?;
    let (worked, told, complained) = said(
        &hypha(&folder, None)
            .args(["work", "a", "--", HYPHA, "conclude", "--finding"])
            .args(["The stand-in concluded", "--refs", "{file}"])
            .output()?,
    );
    assert!(worked, "{complained}");
    assert!(told.starts_with("running a: "), "{told}");
    assert!(
        told.contains(&format!("\na works on {task} \"Profile the importer\"\n")),
        "{told}"
    );
    assert!(told.contains("\nwhat its command writes is kept in "), "{told}");
    assert!(
        told.ends_with(&format!("a ended with exit code 0\na concluded {task}\n")),
        "{told}"
    );
    assert!(shown(&folder, &task)?.starts_with(&format!("{task} task done ")));
    let (_, findings, _) = said(&hypha(&folder, None).args(["find", "--kind", "finding"]).output()?);
    let finding = findings
        .split_whitespace()
        .find(|word| word.starts_with("f-"))
        .ok_or("the conclusion left no finding")?;
    let proof = shown(&folder, finding)?;
    assert!(proof.contains("briefs") && proof.contains("a.md"), "{proof}");
    assert!(!folder.join(".hypha").join("briefs").join("a.md").exists());
    Ok(())
}

#[test]
fn what_the_command_writes_is_kept_in_the_log_of_the_run() -> Result<(), Box<dyn Error>> {
    let (folder, goal) = goal("work-logs")?;
    let task = step(&folder, &goal)?;
    let (worked, told, complained) = said(
        &hypha(&folder, None)
            .args(["work", "a", "--", HYPHA, "conclude", "--finding"])
            .args(["The stand-in concluded", "--refs", "{file}"])
            .output()?,
    );
    assert!(worked, "{complained}");
    let log = folder.join(".hypha").join("runs").join("1.log");
    assert!(told.contains(&format!("kept in {}\n", log.display())), "{told}");
    assert!(fs::read_to_string(&log)?.contains(&format!("concluded {task}")));
    let (_, again, _) = said(
        &hypha(&folder, None)
            .args(["work", "a", "--", HYPHA, "show", "{file}"])
            .output()?,
    );
    assert!(again.contains("kept in "), "{again}");
    assert!(folder.join(".hypha").join("runs").join("2.log").is_file());
    Ok(())
}

#[test]
fn a_command_that_ends_without_a_result_leaves_its_task_open_with_a_checkpoint() -> Result<(), Box<dyn Error>> {
    let (folder, goal) = goal("work-leaves")?;
    let task = step(&folder, &goal)?;
    let (worked, told, _) = said(
        &hypha(&folder, None)
            .args(["work", "a", "--", HYPHA, "show", "{file}"])
            .output()?,
    );
    assert!(worked, "{told}");
    assert!(
        told.ends_with(&format!(
            "a ended with exit code 1\na left {task} without a result: it is handed back with a checkpoint\n"
        )),
        "{told}"
    );
    let left = shown(&folder, &task)?;
    assert!(left.starts_with(&format!("{task} task open ")), "{left}");
    assert!(
        left.contains("the run ended before it concluded: a ended with exit code 1"),
        "{left}"
    );
    Ok(())
}

#[test]
fn a_goal_without_a_task_makes_the_run_a_planning_one() -> Result<(), Box<dyn Error>> {
    let (folder, goal) = goal("work-plans")?;
    let (worked, told, complained) = said(
        &hypha(&folder, None)
            .args(["work", "a", "--", HYPHA, "add", "task", "Profile the importer"])
            .args([
                "--parent",
                &goal,
                "--from",
                &goal,
                "--criterion",
                "a profile names the slowest step",
            ])
            .args(["--refs", "{file}"])
            .output()?,
    );
    assert!(worked, "{complained}");
    assert!(told.contains("\na plans what comes next\n"), "{told}");
    assert!(
        told.ends_with("a ended with exit code 0\na planned: 1 node added, 0 statuses changed\n"),
        "{told}"
    );
    Ok(())
}

#[test]
fn work_without_a_command_uses_the_command_of_the_project() -> Result<(), Box<dyn Error>> {
    let (folder, goal) = goal("work-settings")?;
    let task = step(&folder, &goal)?;
    let command = format!("{HYPHA} conclude --finding Settled --refs {{file}}");
    let (set, _, complained) = said(&hypha(&folder, None).args(["drive", "--command", &command]).output()?);
    assert!(set, "{complained}");
    let (worked, told, complained) = said(&hypha(&folder, None).args(["work", "a"]).output()?);
    assert!(worked, "{complained}");
    assert!(told.ends_with(&format!("a concluded {task}\n")), "{told}");
    Ok(())
}

#[test]
fn work_without_a_command_anywhere_says_where_to_set_one() -> Result<(), Box<dyn Error>> {
    let (folder, goal) = goal("work-no-command")?;
    let task = step(&folder, &goal)?;
    let (worked, told, complained) = said(&hypha(&folder, None).args(["work", "a"]).output()?);
    assert!(!worked && told.is_empty());
    assert!(
        complained.starts_with("error: no command starts an agent yet: "),
        "{complained}"
    );
    assert!(shown(&folder, &task)?.starts_with(&format!("{task} task open ")));
    Ok(())
}

#[test]
fn work_refuses_a_command_that_takes_no_brief() -> Result<(), Box<dyn Error>> {
    let (folder, goal) = goal("work-unbriefed")?;
    let task = step(&folder, &goal)?;
    let (worked, _, complained) = said(
        &hypha(&folder, None)
            .args(["work", "a", "--", HYPHA, "--version"])
            .output()?,
    );
    assert!(!worked);
    assert!(
        complained.starts_with("error: the command has no place for the brief: write {brief} where "),
        "{complained}"
    );
    assert!(complained.ends_with(" [argument]\n"), "{complained}");
    assert!(shown(&folder, &task)?.starts_with(&format!("{task} task open ")));
    Ok(())
}

#[test]
fn a_command_that_cannot_start_fails_the_run_and_frees_its_name() -> Result<(), Box<dyn Error>> {
    let (folder, goal) = goal("work-missing")?;
    let task = step(&folder, &goal)?;
    let (worked, _, complained) = said(
        &hypha(&folder, None)
            .args(["work", "a", "--", "hypha-no-such-command", "{file}"])
            .output()?,
    );
    assert!(!worked);
    assert!(
        complained.starts_with("error: the command did not start or could not be watched: "),
        "{complained}"
    );
    assert!(
        complained.ends_with(": check that it is installed and on PATH [protocol]\n"),
        "{complained}"
    );
    assert!(shown(&folder, &task)?.starts_with(&format!("{task} task open ")));
    let (stopped, _, absent) = said(&hypha(&folder, None).args(["stop", "a"]).output()?);
    assert!(!stopped);
    assert!(absent.starts_with("error: no run of a: "), "{absent}");
    Ok(())
}
