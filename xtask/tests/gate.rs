use std::error::Error;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use hypha_testkit::fresh;
use xtask::gate::{GATE, SESSIONS, SETUP, Step, run, spawn, usage};

const BASE: &str = env!("CARGO_TARGET_TMPDIR");

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..")
}

fn ran(command: &str, root: &Path, failing: Option<&str>) -> (bool, Vec<String>, Vec<String>) {
    let mut programs = Vec::new();
    let mut told = Vec::new();
    let passed = run(
        &[command.to_owned()],
        root,
        &mut |step, _| {
            programs.push(step.arguments.first().copied().unwrap_or_default().to_owned());
            Some(programs.last().map_or("", String::as_str)) != failing
        },
        &mut |line| told.push(line.to_owned()),
    );
    (passed, programs, told)
}

#[test]
fn the_gate_runs_every_session_in_order_and_says_that_it_passed() {
    let (passed, programs, told) = ran(GATE, &root(), None);
    assert!(passed, "{told:?}");
    assert_eq!(programs, ["fmt", "clippy", "llvm-cov"]);
    assert_eq!(
        told,
        [
            "xtask: fmt",
            "xtask: lint",
            "xtask: shape",
            "xtask: test",
            "xtask: passed"
        ]
    );
}

#[test]
fn the_gate_stops_at_the_first_session_that_fails_and_says_how_to_fix_it() {
    let (passed, programs, told) = ran(GATE, &root(), Some("clippy"));
    assert!(!passed);
    assert_eq!(programs, ["fmt", "clippy"]);
    assert_eq!(
        told.last().map(String::as_str),
        Some("xtask: lint failed. Change the code as each lint says. No lint is silenced.")
    );
}

#[test]
fn one_session_runs_alone_and_setup_is_no_part_of_the_gate() {
    assert_eq!(
        ran("fmt", &root(), None),
        (
            true,
            vec!["fmt".to_owned()],
            vec!["xtask: fmt".to_owned(), "xtask: passed".to_owned()]
        )
    );
    assert_eq!(ran(SETUP.name, &root(), None).1, ["install"]);
}

#[test]
fn an_unknown_command_gets_the_usage_which_names_every_command() {
    let (passed, programs, told) = ran("wander", &root(), None);
    assert!(!passed);
    assert_eq!(programs, Vec::<String>::new());
    assert_eq!(told, [usage()]);
    assert!(
        SESSIONS
            .iter()
            .all(|session| usage().contains(&format!("  {:<6} {}\n", session.name, session.holds)))
    );
    assert!(usage().contains(GATE) && usage().contains(SETUP.name));
}

#[test]
fn shape_lists_what_it_finds_and_fails() -> Result<(), Box<dyn Error>> {
    let workspace = fresh(BASE, "shape")?;
    fs::create_dir_all(workspace.join("crates"))?;
    fs::create_dir_all(workspace.join("xtask"))?;
    fs::write(workspace.join("Cargo.toml"), "[workspace]\nmembers = []\n")?;
    fs::write(
        workspace.join("xtask").join("Cargo.toml"),
        "[package]\nname = \"xtask\"\n",
    )?;
    let (passed, _, told) = ran("shape", &workspace, None);
    assert!(!passed);
    assert_eq!(told.len(), 9, "{told:?}");
    assert!(told[1].starts_with("Cargo.toml:1: xtask is a member or a folder, not both: "));
    assert!(told[8].starts_with("xtask: shape failed. "));
    Ok(())
}

#[test]
fn shape_fails_where_no_workspace_is() -> Result<(), Box<dyn Error>> {
    let (passed, _, told) = ran("shape", &fresh(BASE, "nothing")?, None);
    assert!(!passed);
    assert!(told[1].starts_with("cannot read the workspace in "));
    Ok(())
}

#[test]
fn a_step_passes_when_its_program_does() {
    let root = root();
    let step = |program, arguments| Step { program, arguments };
    let same = step("git", &["diff", "--quiet", "--no-index", "Cargo.toml", "Cargo.toml"]);
    let other = step("git", &["diff", "--quiet", "--no-index", "Cargo.toml", "Cargo.lock"]);
    assert!(spawn(&same, &root));
    assert!(!spawn(&other, &root));
    assert!(!spawn(&step("no-such-program", &[]), &root));
}

#[test]
fn the_command_says_the_usage_and_fails_without_a_session_and_passes_with_shape() -> Result<(), Box<dyn Error>> {
    let asked = Command::new(env!("CARGO_BIN_EXE_xtask")).output()?;
    assert!(!asked.status.success());
    assert_eq!(String::from_utf8_lossy(&asked.stdout), format!("{}\n", usage()));
    let shaped = Command::new(env!("CARGO_BIN_EXE_xtask")).arg("shape").output()?;
    assert_eq!(String::from_utf8_lossy(&shaped.stdout), "xtask: shape\nxtask: passed\n");
    assert!(shaped.status.success());
    Ok(())
}
