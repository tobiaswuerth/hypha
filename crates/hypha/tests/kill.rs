mod common;
mod projects;
mod tree;

use std::error::Error;

use common::{hypha, said};
use projects::{goal, shown, step};
use tree::Tree;

#[test]
fn stop_ends_every_process_the_command_started() -> Result<(), Box<dyn Error>> {
    let (folder, goal) = goal("kill-stop")?;
    let task = step(&folder, &goal)?;
    let mut tree = Tree::start(&folder)?;
    let (asked, told, _) = said(&hypha(&folder, None).args(["stop", "a"]).output()?);
    assert!(asked, "{told}");
    assert_eq!(
        tree.rest()?,
        Vec::<String>::new(),
        "a process of the command outlived it"
    );
    let ended = tree.finish()?;
    assert!(ended.status.success());
    let (_, told, _) = said(&ended);
    assert!(told.contains("stopped a: hypha stop ended its command"), "{told}");
    assert!(shown(&folder, &task)?.starts_with(&format!("{task} task open ")));
    Ok(())
}

#[cfg(windows)]
#[test]
fn a_work_that_dies_takes_the_processes_of_its_command_with_it() -> Result<(), Box<dyn Error>> {
    let (folder, goal) = goal("kill-died")?;
    step(&folder, &goal)?;
    let mut tree = Tree::start(&folder)?;
    tree.work.kill()?;
    assert_eq!(
        tree.rest()?,
        Vec::<String>::new(),
        "a process of the command outlived its work"
    );
    Ok(())
}
