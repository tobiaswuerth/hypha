mod common;
mod hearing;
mod listening;
mod projects;
mod tree;

use std::error::Error;
#[cfg(unix)]
use std::process::Command;

use common::{hypha, said};
use projects::{goal, shown, step};
use tree::Tree;

#[test]
fn stop_ends_every_process_the_command_started() -> Result<(), Box<dyn Error>> {
    let (folder, goal) = goal("kill-stop")?;
    let task = step(&folder, &goal)?;
    let mut tree = Tree::start(&folder, true)?;
    let (asked, told, _) = said(&hypha(&folder, None).args(["stop", "a"]).output()?);
    assert!(asked, "{told}");
    assert_eq!(
        tree.rest()?,
        Vec::<String>::new(),
        "a process of the command outlived it"
    );
    let (ended, told) = tree.finish()?;
    assert!(ended);
    assert!(told.contains("stopped a: hypha stop ended its command"), "{told}");
    assert!(shown(&folder, &task)?.starts_with(&format!("{task} task open ")));
    Ok(())
}

#[cfg(windows)]
#[test]
fn a_work_that_dies_takes_the_processes_of_its_command_with_it() -> Result<(), Box<dyn Error>> {
    let (folder, goal) = goal("kill-died")?;
    step(&folder, &goal)?;
    let mut tree = Tree::start(&folder, true)?;
    tree.work.kill()?;
    assert_eq!(
        tree.rest()?,
        Vec::<String>::new(),
        "a process of the command outlived its work"
    );
    Ok(())
}

#[test]
fn a_command_that_ends_while_its_child_lives_ends_its_run_and_takes_the_child_with_it() -> Result<(), Box<dyn Error>> {
    let (folder, goal) = goal("kill-left")?;
    step(&folder, &goal)?;
    let mut tree = Tree::start(&folder, false)?;
    assert_eq!(
        tree.rest()?,
        Vec::<String>::new(),
        "a process the command left behind outlived its run"
    );
    let (ended, told) = tree.finish()?;
    assert!(ended, "{told}");
    Ok(())
}

#[cfg(unix)]
#[test]
fn a_signal_to_a_work_ends_its_command_with_what_it_started_and_hands_the_task_back() -> Result<(), Box<dyn Error>> {
    for signal in ["INT", "TERM", "HUP"] {
        let (folder, goal) = goal(&format!("kill-signal-{signal}"))?;
        let task = step(&folder, &goal)?;
        let mut tree = Tree::start(&folder, true)?;
        let sent = Command::new("kill")
            .args([format!("-{signal}"), tree.work.id().to_string()])
            .status()?;
        assert!(sent.success(), "kill -{signal} failed");
        assert_eq!(
            tree.rest()?,
            Vec::<String>::new(),
            "a process of the command outlived SIG{signal}"
        );
        let (ended, told) = tree.finish()?;
        assert!(ended, "SIG{signal}: {told}");
        assert!(
            shown(&folder, &task)?.starts_with(&format!("{task} task open ")),
            "SIG{signal} left the task held"
        );
    }
    Ok(())
}
