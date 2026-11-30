use std::error::Error;
use std::path::Path;
use std::process::{Command, Output};

use hypha_testkit::fresh;

const BASE: &str = env!("CARGO_TARGET_TMPDIR");
const SYNCED: [&str; 3] = ["OneDrive", "OneDriveCommercial", "OneDriveConsumer"];

fn hypha(folder: &Path, argument: &str) -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_hypha"));
    command.arg(argument).current_dir(folder).env_remove("HYPHA_AGENT");
    for name in SYNCED {
        command.env_remove(name);
    }
    command
}

fn said(output: &Output) -> (bool, String, String) {
    let texts = [&output.stdout, &output.stderr].map(|text| String::from_utf8_lossy(text).into_owned());
    let [told, complained] = texts;
    (output.status.success(), told, complained)
}

#[test]
fn the_version_is_that_of_the_workspace() -> Result<(), Box<dyn Error>> {
    let folder = fresh(BASE, "version")?;
    let expected = format!("hypha {}\n", env!("CARGO_PKG_VERSION"));
    assert_eq!(
        said(&hypha(&folder, "--version").output()?),
        (true, expected, String::new())
    );
    Ok(())
}

#[test]
fn init_creates_the_store_and_orient_finds_it_under_the_agents_name() -> Result<(), Box<dyn Error>> {
    let folder = fresh(BASE, "commands")?;
    let (created, briefing, _) = said(&hypha(&folder, "init").output()?);
    assert!(created);
    assert!(folder.join(".hypha").join("store.db").is_file());
    assert!(briefing.contains("YOU        unnamed"));
    assert!(briefing.ends_with("ATTENTION  none\n"));
    let (oriented, briefing, _) = said(&hypha(&folder, "orient").env("HYPHA_AGENT", "a").output()?);
    assert!(oriented);
    assert!(briefing.contains("YOU        agent a\n"));
    Ok(())
}

#[test]
fn a_project_in_a_synced_folder_is_told_so() -> Result<(), Box<dyn Error>> {
    let folder = fresh(BASE, "synced")?;
    let (created, briefing, _) = said(&hypha(&folder, "init").env("OneDriveCommercial", BASE).output()?);
    assert!(created);
    assert!(briefing.contains("ATTENTION  1\n  ! The store lies in the synced folder"));
    Ok(())
}

#[test]
fn a_failure_goes_to_the_error_stream_and_fails_the_command() -> Result<(), Box<dyn Error>> {
    let folder = fresh(BASE, "failure")?;
    let (oriented, told, complained) = said(&hypha(&folder, "orient").output()?);
    assert!(!oriented);
    assert_eq!(told, "");
    assert!(complained.starts_with("error: no project in "));
    assert!(complained.ends_with("[missing]\n"));
    Ok(())
}
