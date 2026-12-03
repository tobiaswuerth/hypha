mod common;

use std::error::Error;
use std::path::Path;

use common::{hypha, said};
use hypha_testkit::fresh;

const HYPHA: &str = env!("CARGO_BIN_EXE_hypha");

fn added(folder: &Path, arguments: &[&str]) -> Result<String, Box<dyn Error>> {
    let (done, told, complained) = said(&hypha(folder, None).arg("add").args(arguments).output()?);
    assert!(done, "{complained}");
    let id = told
        .strip_prefix("added ")
        .and_then(|rest| rest.split_whitespace().next())
        .ok_or("add named no id")?;
    Ok(id.to_owned())
}

fn goal(name: &str) -> Result<(std::path::PathBuf, String), Box<dyn Error>> {
    let folder = fresh!(name)?;
    assert!(hypha(&folder, None).arg("init").output()?.status.success());
    let goal = added(
        &folder,
        &[
            "goal",
            "Cut the import time",
            "--criterion",
            "a 10k-row import takes under 2 s",
        ],
    )?;
    Ok((folder, goal))
}

fn step(folder: &Path, goal: &str) -> Result<String, Box<dyn Error>> {
    added(
        folder,
        &[
            "task",
            "Profile the importer",
            "--parent",
            goal,
            "--criterion",
            "a profile names the slowest step",
        ],
    )
}

fn shown(folder: &Path, id: &str) -> Result<String, Box<dyn Error>> {
    let (found, told, complained) = said(&hypha(folder, None).args(["show", id]).output()?);
    assert!(found, "{complained}");
    Ok(told)
}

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
            .args(["--parent", &goal, "--criterion", "a profile names the slowest step"])
            .args(["--refs", "{file}"])
            .output()?,
    );
    assert!(worked, "{complained}");
    assert!(told.contains("\na plans what comes next\n"), "{told}");
    assert!(
        told.ends_with("a ended with exit code 0\na planned: 1 node added\n"),
        "{told}"
    );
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
        complained.starts_with("error: the command takes no brief: put {brief} where "),
        "{complained}"
    );
    assert!(complained.ends_with(" [argument]\n"), "{complained}");
    assert!(shown(&folder, &task)?.starts_with(&format!("{task} task open ")));
    Ok(())
}
