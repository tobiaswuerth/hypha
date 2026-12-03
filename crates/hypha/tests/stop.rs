mod common;
mod projects;

use std::error::Error;
use std::io::{BufRead, BufReader};
use std::process::Stdio;

use common::{hypha, said};
use projects::{goal, shown, step};

#[cfg(windows)]
const IDLE: [&str; 4] = [
    "powershell",
    "-NoProfile",
    "-Command",
    "Start-Sleep -Seconds 120 # {file}",
];
#[cfg(not(windows))]
const IDLE: [&str; 3] = ["sh", "-c", "sleep 120 # {file}"];

#[test]
fn stop_ends_a_running_command_and_a_second_work_of_the_name_is_refused() -> Result<(), Box<dyn Error>> {
    let (folder, goal) = goal("stop-ends")?;
    let task = step(&folder, &goal)?;
    let mut running = hypha(&folder, None)
        .args(["work", "a", "--"])
        .args(IDLE)
        .stdout(Stdio::piped())
        .spawn()?;
    let output = running.stdout.take().ok_or("the run has no output")?;
    let mut lines = BufReader::new(output).lines();
    let mut heard = Vec::new();
    while !heard
        .last()
        .is_some_and(|line: &String| line.starts_with("what its command writes is kept in "))
    {
        heard.push(lines.next().ok_or("the run ended before it started its command")??);
    }
    assert!(
        heard.first().is_some_and(|line| line.starts_with("running a: ")),
        "{heard:?}"
    );
    let (twice, _, refused) = said(&hypha(&folder, None).args(["work", "a", "--"]).args(IDLE).output()?);
    assert!(!twice);
    assert!(refused.starts_with("error: a runs already: "), "{refused}");
    let (asked, told, _) = said(&hypha(&folder, None).args(["stop", "a"]).output()?);
    assert!(asked, "{told}");
    assert_eq!(told, "asked a's run to stop: its command ends within seconds\n");
    let rest: Vec<String> = lines.collect::<Result<_, _>>()?;
    assert!(running.wait()?.success());
    assert_eq!(
        rest.first().map(String::as_str),
        Some("stopped a: hypha stop ended its command")
    );
    let (stopped, _, absent) = said(&hypha(&folder, None).args(["stop", "a"]).output()?);
    assert!(!stopped);
    assert!(absent.starts_with("error: no run of a: "), "{absent}");
    assert!(shown(&folder, &task)?.starts_with(&format!("{task} task open ")));
    Ok(())
}
