use std::env;
use std::error::Error;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use hypha_testkit::fresh;
use xtask::files::UNTRACKED;
use xtask::gate::{BIOME, GATE, Machine, NPM, SESSIONS, SETUP, SETUP_STEPS, Step, TSC, run, spawn, usage};
use xtask::pinned::{ALIAS, LINKS, LINTS, steers};

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..")
}

fn sound(name: &str) -> Result<PathBuf, Box<dyn Error>> {
    let root = fresh!(name)?;
    for folder in ["crates", "xtask", ".cargo"] {
        fs::create_dir_all(root.join(folder))?;
    }
    let manifest = format!(
        "[workspace]\nmembers = [\"xtask\"]\n\n{LINTS}\n[profile.release]\noverflow-checks = true\n\n\
         [workspace.metadata.layers]\nxtask = []\n"
    );
    fs::write(root.join("Cargo.toml"), manifest)?;
    fs::write(
        root.join(".cargo/config.toml"),
        format!("{LINKS}[alias]\nxtask = \"{ALIAS}\"\n"),
    )?;
    fs::write(
        root.join("xtask/Cargo.toml"),
        "[package]\nname = \"xtask\"\nversion.workspace = true\nedition.workspace = true\n\
         rust-version.workspace = true\npublish.workspace = true\n\n[lints]\nworkspace = true\n",
    )?;
    Ok(root)
}

fn ran(command: &str, root: &Path, failing: Option<&str>) -> (bool, Vec<String>, Vec<String>) {
    ran_on(command, root, &Machine::default(), failing)
}

fn ran_on(command: &str, root: &Path, machine: &Machine, failing: Option<&str>) -> (bool, Vec<String>, Vec<String>) {
    let mut programs = Vec::new();
    let mut told = Vec::new();
    let passed = run(
        &[command.to_owned()],
        root,
        machine,
        &mut |step, _| {
            programs.push(step.arguments.first().copied().unwrap_or_default().to_owned());
            Some(programs.last().map_or("", String::as_str)) != failing
        },
        &mut |_, _| Some(Vec::new()),
        &mut |line| told.push(line.to_owned()),
    );
    (passed, programs, told)
}

fn unsteered() -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_xtask"));
    for (name, _) in env::vars_os().filter(|(name, _)| steers(&name.to_string_lossy())) {
        command.env_remove(name);
    }
    command
}

#[test]
fn the_gate_runs_every_session_fast_ones_first_and_says_that_it_passed() -> Result<(), Box<dyn Error>> {
    let (passed, programs, told) = ran(GATE, &sound("order")?, None);
    assert!(passed, "{told:?}");
    assert_eq!(
        programs,
        [
            "fmt", BIOME, "clippy", BIOME, TSC, "llvm-cov", "--test", "build", "--test"
        ]
    );
    assert_eq!(
        told,
        [
            "xtask: files",
            "xtask: fmt",
            "xtask: shape",
            "xtask: lint",
            "xtask: inputs",
            "xtask: test",
            "xtask: passed"
        ]
    );
    Ok(())
}

#[test]
fn the_gate_stops_at_the_first_session_that_fails_and_says_how_to_fix_it() -> Result<(), Box<dyn Error>> {
    let (passed, programs, told) = ran(GATE, &sound("stop")?, Some("clippy"));
    assert!(!passed);
    assert_eq!(programs, ["fmt", BIOME, "clippy"]);
    assert_eq!(
        told.last().map(String::as_str),
        Some(
            "xtask: lint failed. Change the code as each lint or type error says. No lint is silenced, no type \
             is loosened."
        )
    );
    Ok(())
}

#[test]
fn a_stray_file_stops_the_gate_before_any_build() {
    let mut programs = Vec::new();
    let mut told = Vec::new();
    let passed = run(
        &[GATE.to_owned()],
        &root(),
        &Machine::default(),
        &mut |step, _| {
            programs.push(step.program);
            true
        },
        &mut |step, _| {
            Some(if *step == UNTRACKED {
                b"stray.rs\0".to_vec()
            } else {
                Vec::new()
            })
        },
        &mut |line| told.push(line.to_owned()),
    );
    assert!(!passed);
    assert_eq!(programs, Vec::<&str>::new());
    assert_eq!(
        told,
        [
            "xtask: files",
            "stray.rs:1: git neither tracks nor ignores it: git add -N stray.rs, or name it in .gitignore",
            "xtask: files failed. Change the files as each finding says. No finding is silenced."
        ]
    );
}

#[test]
fn one_session_runs_alone_and_setup_is_no_part_of_the_gate() {
    assert_eq!(
        ran("fmt", &root(), None),
        (
            true,
            vec!["fmt".to_owned(), BIOME.to_owned()],
            vec!["xtask: fmt".to_owned(), "xtask: passed".to_owned()]
        )
    );
    assert_eq!(ran(SETUP.name, &root(), None).1, ["install", "ci"]);
    let npm = SETUP_STEPS.iter().find(|step| step.arguments.first() == Some(&"ci"));
    assert_eq!(npm.map(|step| step.program), Some(NPM));
    assert_eq!(NPM, if cfg!(windows) { "npm.cmd" } else { "npm" });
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
    let workspace = fresh!("shape")?;
    fs::create_dir_all(workspace.join("crates"))?;
    fs::create_dir_all(workspace.join("xtask"))?;
    fs::write(workspace.join("Cargo.toml"), "[workspace]\nmembers = []\n")?;
    fs::write(
        workspace.join("xtask").join("Cargo.toml"),
        "[package]\nname = \"xtask\"\n",
    )?;
    let (passed, _, told) = ran("shape", &workspace, None);
    assert!(!passed);
    assert_eq!(told.len(), 13, "{told:?}");
    assert!(
        told.iter()
            .any(|line| line.starts_with("Cargo.toml:1: xtask is a member or a folder, not both: "))
    );
    assert!(
        told.last()
            .is_some_and(|line| line.starts_with("xtask: shape failed. "))
    );
    Ok(())
}

#[test]
fn shape_fails_where_no_workspace_is() -> Result<(), Box<dyn Error>> {
    let (passed, _, told) = ran("shape", &fresh!("nothing")?, None);
    assert!(!passed);
    assert!(
        told.get(1)
            .is_some_and(|line| line.starts_with("cannot read the workspace in "))
    );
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
fn shape_fails_where_a_variable_steers_the_build() -> Result<(), Box<dyn Error>> {
    let machine = Machine {
        home: String::new(),
        variables: vec![
            ("RUSTFLAGS".to_owned(), "--cap-lints=warn".to_owned()),
            ("CARGO_INCREMENTAL".to_owned(), "0".to_owned()),
        ],
    };
    let (passed, _, told) = ran_on("shape", &sound("steered")?, &machine, None);
    assert!(!passed);
    assert_eq!(
        told,
        [
            "xtask: shape",
            "RUSTFLAGS is set, and it can loosen the lint table or the tested build: unset it for the gate, or ask \
             the maintainer",
            "xtask: shape failed. Change the code as each finding says. No finding is silenced."
        ]
    );
    Ok(())
}

#[test]
fn the_command_says_the_usage_and_fails_without_a_session_and_passes_with_shape() -> Result<(), Box<dyn Error>> {
    let asked = unsteered().output()?;
    assert!(!asked.status.success());
    assert_eq!(String::from_utf8_lossy(&asked.stdout), format!("{}\n", usage()));
    let shaped = unsteered().arg("shape").output()?;
    assert_eq!(String::from_utf8_lossy(&shaped.stdout), "xtask: shape\nxtask: passed\n");
    assert!(shaped.status.success());
    Ok(())
}

#[test]
fn the_command_reads_the_variables_of_its_environment() -> Result<(), Box<dyn Error>> {
    let steered = unsteered()
        .arg("shape")
        .env("CARGO_PROFILE_DEV_OVERFLOW_CHECKS", "false")
        .output()?;
    assert!(!steered.status.success());
    assert_eq!(
        String::from_utf8_lossy(&steered.stdout),
        "xtask: shape\nCARGO_PROFILE_DEV_OVERFLOW_CHECKS is set, and it can loosen the lint table or the tested \
         build: unset it for the gate, or ask the maintainer\nxtask: shape failed. Change the code as each \
         finding says. No finding is silenced.\n"
    );
    Ok(())
}
