mod common;

use std::error::Error;
use std::io::{BufRead, BufReader};
use std::path::Path;
use std::process::Stdio;

use common::{hypha, said};
use hypha_testkit::fresh;

const HYPHA: &str = env!("CARGO_BIN_EXE_hypha");

fn initialised(folder: &Path) -> Result<(), Box<dyn Error>> {
    assert!(hypha(folder, None).arg("init").output()?.status.success());
    Ok(())
}

fn absent(folder: &Path) -> Result<(), Box<dyn Error>> {
    let (stopped, _, complained) = said(&hypha(folder, None).args(["stop", "a"]).output()?);
    assert!(!stopped);
    assert_eq!(
        complained,
        "error: no run of a: hypha run a -- <command> starts one [missing]\n"
    );
    Ok(())
}

#[test]
fn a_run_says_when_its_command_ends_and_frees_its_name() -> Result<(), Box<dyn Error>> {
    let folder = fresh!("run-ends")?;
    initialised(&folder)?;
    let (ran, told, complained) = said(
        &hypha(&folder, None)
            .args(["run", "a", "--", HYPHA, "--version"])
            .output()?,
    );
    assert!(ran, "{complained}");
    assert!(
        told.starts_with(&format!("running a: {HYPHA} --version (hypha stop a ends it)\n")),
        "{told}"
    );
    assert!(
        told.contains(&format!("hypha {}\n", env!("CARGO_PKG_VERSION"))),
        "{told}"
    );
    assert!(told.ends_with("a ended with exit code 0\n"), "{told}");
    absent(&folder)
}

#[test]
fn stop_ends_a_running_command_and_a_second_run_of_the_name_is_refused() -> Result<(), Box<dyn Error>> {
    let folder = fresh!("run-stops")?;
    initialised(&folder)?;
    let mut running = hypha(&folder, None)
        .args(["run", "a", "--", HYPHA, "mcp"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()?;
    let output = running.stdout.take().ok_or("the run has no output")?;
    let mut lines = BufReader::new(output).lines();
    let first = lines.next().ok_or("the run said nothing")??;
    assert_eq!(first, format!("running a: {HYPHA} mcp (hypha stop a ends it)"));
    let (twice, _, refused) = said(
        &hypha(&folder, None)
            .args(["run", "a", "--", HYPHA, "--version"])
            .output()?,
    );
    assert!(!twice);
    assert!(refused.starts_with("error: a runs already: "), "{refused}");
    let (asked, told, _) = said(&hypha(&folder, None).args(["stop", "a"]).output()?);
    assert!(asked, "{told}");
    let rest: Vec<String> = lines.collect::<Result<_, _>>()?;
    assert!(running.wait()?.success());
    assert_eq!(rest, ["stopped a: hypha stop ended its command"]);
    absent(&folder)
}

#[test]
fn a_command_that_cannot_start_fails_and_frees_its_name() -> Result<(), Box<dyn Error>> {
    let folder = fresh!("run-missing")?;
    initialised(&folder)?;
    let (ran, _, complained) = said(
        &hypha(&folder, None)
            .args(["run", "a", "--", "hypha-no-such-command"])
            .output()?,
    );
    assert!(!ran);
    assert!(
        complained.starts_with("error: the command did not start or could not be watched: "),
        "{complained}"
    );
    assert!(
        complained.ends_with(": check that it is installed and on PATH [protocol]\n"),
        "{complained}"
    );
    absent(&folder)
}
