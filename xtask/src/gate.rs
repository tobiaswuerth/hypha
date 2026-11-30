use std::iter::once;
use std::path::Path;
use std::process::Command;

use crate::shape::violations;
use crate::workspace::read;

pub const GATE: &str = "gate";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Step {
    pub program: &'static str,
    pub arguments: &'static [&'static str],
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Work {
    Commands(&'static [Step]),
    Shape,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Session {
    pub name: &'static str,
    pub holds: &'static str,
    pub work: Work,
    pub fix: &'static str,
}

pub const SESSIONS: [Session; 4] = [
    Session {
        name: "fmt",
        holds: "one format",
        work: Work::Commands(&[Step {
            program: "cargo",
            arguments: &["fmt", "--all", "--check"],
        }]),
        fix: "Run `cargo fmt --all`.",
    },
    Session {
        name: "lint",
        holds: "the lint table of Cargo.toml",
        work: Work::Commands(&[Step {
            program: "cargo",
            arguments: &["clippy", "--workspace", "--all-targets", "--locked"],
        }]),
        fix: "Change the code as each lint says. No lint is silenced.",
    },
    Session {
        name: "shape",
        holds: "layers, inheritance, effects at the edge, sizes and names",
        work: Work::Shape,
        fix: "Change the code as each finding says. No finding is silenced.",
    },
    Session {
        name: "test",
        holds: "every test passes and runs every line",
        work: Work::Commands(&[Step {
            program: "cargo",
            arguments: &[
                "llvm-cov",
                "--workspace",
                "--locked",
                "--fail-under-lines",
                "100",
                "--show-missing-lines",
            ],
        }]),
        fix: "Fix the failing test, or add a test through a public function for each line listed. \
              `cargo xtask setup` installs cargo-llvm-cov.",
    },
];

pub const SETUP: Session = Session {
    name: "setup",
    holds: "the tools the gate runs are installed",
    work: Work::Commands(&[Step {
        program: "cargo",
        arguments: &["install", "--locked", "cargo-llvm-cov@0.9.2"],
    }]),
    fix: "Read cargo's message above: it needs the network and a C compiler.",
};

pub fn run(
    arguments: &[String],
    root: &Path,
    spawn: &mut dyn FnMut(&Step, &Path) -> bool,
    tell: &mut dyn FnMut(&str),
) -> bool {
    let wanted = arguments.first().map_or("", String::as_str);
    let sessions: Vec<&Session> = SESSIONS
        .iter()
        .chain(once(&SETUP))
        .filter(|session| wanted == session.name || within(wanted, session))
        .collect();
    if sessions.is_empty() {
        tell(&usage());
        return false;
    }
    let failed = sessions.iter().find(|session| {
        tell(&format!("xtask: {}", session.name));
        !passes(session, root, spawn, tell)
    });
    match failed {
        Some(session) => tell(&format!("xtask: {} failed. {}", session.name, session.fix)),
        None => tell("xtask: passed"),
    }
    failed.is_none()
}

#[must_use]
pub fn spawn(step: &Step, root: &Path) -> bool {
    Command::new(step.program)
        .args(step.arguments)
        .current_dir(root)
        .status()
        .is_ok_and(|status| status.success())
}

#[must_use]
pub fn usage() -> String {
    let gate = format!("  {GATE:<6} every session below but setup, stopping at the first that fails");
    let sessions = SESSIONS
        .iter()
        .chain(once(&SETUP))
        .map(|session| format!("  {:<6} {}", session.name, session.holds));
    let lines: Vec<String> = once("usage: cargo xtask <command>".to_owned())
        .chain(once(gate))
        .chain(sessions)
        .collect();
    lines.join("\n")
}

fn within(wanted: &str, session: &Session) -> bool {
    wanted == GATE && session.name != SETUP.name
}

fn passes(
    session: &Session,
    root: &Path,
    spawn: &mut dyn FnMut(&Step, &Path) -> bool,
    tell: &mut dyn FnMut(&str),
) -> bool {
    match session.work {
        Work::Commands(steps) => steps.iter().all(|step| spawn(step, root)),
        Work::Shape => match read(root) {
            Ok(workspace) => {
                let found = violations(&workspace);
                for violation in &found {
                    tell(&violation.to_string());
                }
                found.is_empty()
            }
            Err(error) => {
                tell(&format!("cannot read the workspace in {}: {error}", root.display()));
                false
            }
        },
    }
}
