mod common;
mod projects;

use std::error::Error;
use std::path::Path;
use std::process::Command;

use common::{hypha, said};
use projects::{added, goal, shown, step};

const PLACE: &str = "is part of a goal the human set: add --parent <goal>, or --parent <task> for a part of a task; \
                     hypha find --kind goal lists the goals [refused]\n";

fn in_role(folder: &Path, role: &str) -> Command {
    let mut command = hypha(folder, Some("a"));
    command.env("HYPHA_ROLE", role);
    command
}

fn refused(command: &mut Command) -> Result<String, Box<dyn Error>> {
    let (done, told, complained) = said(&command.output()?);
    assert!(!done, "{told}");
    Ok(complained)
}

fn accepted(command: &mut Command) -> Result<String, Box<dyn Error>> {
    let (done, told, complained) = said(&command.output()?);
    assert!(done, "{complained}");
    let id = told
        .strip_prefix("added ")
        .or_else(|| told.strip_prefix("updated "))
        .and_then(|rest| rest.split_whitespace().next())
        .ok_or("the answer named no id")?;
    Ok(id.to_owned())
}

#[test]
fn a_planner_adds_no_task_and_no_goal_outside_the_goals_of_the_human() -> Result<(), Box<dyn Error>> {
    let (folder, goal) = goal("places-plan")?;
    let task = step(&folder, &goal)?;
    let loose_task = [
        "add",
        "task",
        "Count the rows of each table",
        "--from",
        goal.as_str(),
        "--criterion",
        "a timing names the slow step",
    ];
    let answer = refused(in_role(&folder, "plan").args(loose_task))?;
    assert!(
        answer.starts_with(&format!("error: a task an agent adds {PLACE}")),
        "{answer}"
    );
    let loose_goal = [
        "add",
        "goal",
        "The sample tables are checked in",
        "--criterion",
        "samples/ holds the tables",
        "--blocks",
        task.as_str(),
    ];
    let answer = refused(in_role(&folder, "plan").args(loose_goal))?;
    assert!(
        answer.starts_with(&format!("error: a goal an agent adds {PLACE}")),
        "{answer}"
    );
    let placed = accepted(in_role(&folder, "plan").args(loose_task).args(["--parent", &goal]))?;
    assert!(shown(&folder, &placed)?.contains(&format!("part_of {goal} goal open")));
    let sub = accepted(in_role(&folder, "plan").args(loose_goal).args(["--parent", &goal]))?;
    assert!(shown(&folder, &sub)?.contains(&format!("part_of {goal} goal open")));
    let part = [
        "add",
        "task",
        "Check in the tables",
        "--parent",
        sub.as_str(),
        "--from",
        sub.as_str(),
        "--criterion",
        "samples/ holds the tables",
    ];
    accepted(in_role(&folder, "plan").args(part))?;
    let (found, listed, _) = said(&hypha(&folder, None).args(["find", "--kind", "goal"]).output()?);
    assert!(found);
    assert_eq!(listed.matches(" goal open ").count(), 2, "{listed}");
    Ok(())
}

#[test]
fn an_agent_places_a_part_only_under_what_reaches_something_the_human_set() -> Result<(), Box<dyn Error>> {
    let (folder, _) = goal("places-parts")?;
    let loose = added(&folder, &["task", "Tidy the docs", "--criterion", "the docs build"])?;
    let part = [
        "add",
        "task",
        "Fix the broken links",
        "--parent",
        loose.as_str(),
        "--criterion",
        "no link is broken",
    ];
    let split = accepted(in_role(&folder, "plan").args(part))?;
    assert!(shown(&folder, &split)?.contains(&format!("part_of {loose} task open")));
    let missing = refused(
        in_role(&folder, "plan")
            .args(["add", "task", "Fix it", "--parent", "t-zzzz"])
            .args(["--criterion", "it works"]),
    )?;
    assert!(missing.starts_with("error: no node t-zzzz"), "{missing}");
    Ok(())
}

#[test]
fn an_agent_cannot_take_a_task_out_of_every_goal_but_may_move_it() -> Result<(), Box<dyn Error>> {
    let (folder, goal) = goal("places-unlink")?;
    let task = step(&folder, &goal)?;
    let other = added(
        &folder,
        &[
            "goal",
            "Keep the import small",
            "--criterion",
            "the import is under 1 MB",
        ],
    )?;
    let unlink = format!("part_of:{goal}");
    let answer = refused(in_role(&folder, "plan").args(["update", &task, "--unlink", &unlink]))?;
    let expected = format!(
        "error: {task} would be part of no goal the human set: put it under another in the same call with --link \
         part_of:<goal> [refused]\n"
    );
    assert!(answer.starts_with(&expected), "{answer}");
    assert!(shown(&folder, &task)?.contains(&format!("part_of {goal} goal open")));
    let link = format!("part_of:{other}");
    accepted(in_role(&folder, "plan").args(["update", &task, "--link", &link, "--unlink", &unlink]))?;
    let moved = shown(&folder, &task)?;
    assert!(moved.contains(&format!("part_of {other} goal open")), "{moved}");
    assert!(!moved.contains(&format!("part_of {goal} ")), "{moved}");
    accepted(hypha(&folder, None).args(["update", &task, "--unlink", &link]))?;
    Ok(())
}

#[test]
fn the_human_adds_goals_and_tasks_of_their_own_anywhere() -> Result<(), Box<dyn Error>> {
    let (folder, _) = goal("places-human")?;
    added(
        &folder,
        &["goal", "Ship the docs", "--criterion", "the docs are online"],
    )?;
    let (done, told, complained) = said(
        &hypha(&folder, None)
            .args(["add", "task", "Read the logs", "--criterion", "the errors are named"])
            .output()?,
    );
    assert!(done, "{complained}");
    assert!(told.contains("serves no goal"), "{told}");
    Ok(())
}

#[test]
fn a_task_of_no_goal_handed_back_as_blocked_holds_the_goal_it_waits_on() -> Result<(), Box<dyn Error>> {
    let (folder, _) = goal("places-blocked")?;
    let loose = added(&folder, &["task", "Tidy the docs", "--criterion", "the docs build"])?;
    let (claimed, told, complained) = said(&hypha(&folder, Some("a")).args(["next", "--task", &loose]).output()?);
    assert!(claimed, "{complained}");
    assert!(told.contains(&loose), "{told}");
    let (concluded, told, complained) = said(
        &hypha(&folder, Some("a"))
            .args([
                "conclude",
                "--release",
                "--remaining",
                "build the docs",
                "--blocked",
                "The docs tool is installed",
            ])
            .output()?,
    );
    assert!(concluded, "{complained}");
    let waits = told
        .split_whitespace()
        .find(|word| word.starts_with("g-"))
        .ok_or("no goal named")?;
    assert!(shown(&folder, waits)?.contains(&format!("part_of {loose} task open")));
    Ok(())
}
