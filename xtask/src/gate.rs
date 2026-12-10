use core::fmt::Display;
use std::iter::once;
use std::path::Path;
use std::process::Command;

use crate::shape::violations;
use crate::workspace::read;
use crate::{files, inputs, pinned};

pub const GATE: &str = "gate";

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Machine {
    pub home: String,
    pub variables: Vec<(String, String)>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Step {
    pub program: &'static str,
    pub arguments: &'static [&'static str],
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Work {
    Commands(&'static [Step]),
    Files,
    Shape,
    Inputs,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Session {
    pub name: &'static str,
    pub holds: &'static str,
    pub work: Work,
    pub fix: &'static str,
}

pub const BIOME: &str = "node_modules/@biomejs/biome/bin/biome";
pub const TSC: &str = "node_modules/typescript/bin/tsc";
pub const NPM: &str = if cfg!(windows) { "npm.cmd" } else { "npm" };

pub const SESSIONS: [Session; 6] = [
    Session {
        name: "files",
        holds: "git tracks or ignores every file, ignores none the build reads, and tracked text is clean",
        work: Work::Files,
        fix: "Change the files as each finding says. No finding is silenced.",
    },
    Session {
        name: "fmt",
        holds: "one format, of the Rust code and of the page",
        work: Work::Commands(&[
            Step {
                program: "cargo",
                arguments: &["fmt", "--all", "--check"],
            },
            Step {
                program: "node",
                arguments: &[BIOME, "format"],
            },
        ]),
        fix: "Run `cargo fmt --all` and `node node_modules/@biomejs/biome/bin/biome format --write`.",
    },
    Session {
        name: "shape",
        holds: "layers, pinned configuration, effects at the edge, declared modules, lessons, sizes and names",
        work: Work::Shape,
        fix: "Change the code as each finding says. No finding is silenced.",
    },
    Session {
        name: "lint",
        holds: "the lint table of Cargo.toml, the page's lints of biome.jsonc and its types",
        work: Work::Commands(&[
            Step {
                program: "cargo",
                arguments: &["clippy", "--workspace", "--all-targets", "--locked"],
            },
            Step {
                program: "node",
                arguments: &[BIOME, "lint", "--error-on-warnings"],
            },
            Step {
                program: "node",
                arguments: &[TSC, "-p", "tsconfig.json"],
            },
        ]),
        fix: "Change the code as each lint or type error says. No lint is silenced, no type is loosened.",
    },
    Session {
        name: "inputs",
        holds: "the build reads only files git tracks",
        work: Work::Inputs,
        fix: "Track each file the build reads, as each finding says. No finding is silenced.",
    },
    Session {
        name: "test",
        holds: "every test passes and runs every line and function; the page's every branch, and in a browser",
        work: Work::Commands(&[
            Step {
                program: "cargo",
                arguments: &[
                    "llvm-cov",
                    "--workspace",
                    "--locked",
                    "--fail-uncovered-lines",
                    "0",
                    "--fail-uncovered-functions",
                    "0",
                    "--show-missing-lines",
                ],
            },
            Step {
                program: "node",
                arguments: &[
                    "--test",
                    "--test-reporter=spec",
                    "--experimental-test-coverage",
                    "--test-coverage-include=crates/web/page/*.js",
                    "--test-coverage-lines=100",
                    "--test-coverage-branches=100",
                    "--test-coverage-functions=100",
                    "crates/web/page/tests/*.test.js",
                ],
            },
            Step {
                program: "cargo",
                arguments: &["build", "--locked", "--bin", "hypha"],
            },
            Step {
                program: "node",
                arguments: &["--test", "--test-reporter=spec", "crates/web/page/tests/browser.e2e.js"],
            },
        ]),
        fix: "Fix the failing test, or add a test through a public function for each line listed and for each \
              function the table counts as missed. A closure that never runs is a missed function: map errors \
              with a named function. For the page, add a test in crates/web/page/tests for each line, branch and \
              function its table names. `cargo xtask setup` installs cargo-llvm-cov and the page's tools; the \
              browser test drives Chrome or Edge, or the browser HYPHA_BROWSER names.",
    },
];

pub const SETUP_STEPS: [Step; 2] = [
    Step {
        program: "cargo",
        arguments: &["install", "--locked", "cargo-llvm-cov@0.9.2"],
    },
    Step {
        program: NPM,
        arguments: &["ci", "--ignore-scripts", "--no-audit", "--no-fund"],
    },
];

pub const SETUP: Session = Session {
    name: "setup",
    holds: "the tools the gate runs are installed",
    work: Work::Commands(&SETUP_STEPS),
    fix: "Read the message above: cargo needs the network and a C compiler, npm needs Node.js 24 or later.",
};

pub fn run(
    arguments: &[String],
    root: &Path,
    machine: &Machine,
    spawn: &mut dyn FnMut(&Step, &Path) -> bool,
    capture: &mut dyn FnMut(&Step, &Path) -> Option<Vec<u8>>,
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
        !passes(session, root, machine, spawn, capture, tell)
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
pub fn capture(step: &Step, root: &Path) -> Option<Vec<u8>> {
    Command::new(step.program)
        .args(step.arguments)
        .current_dir(root)
        .output()
        .ok()
        .filter(|output| output.status.success())
        .map(|output| output.stdout)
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
    machine: &Machine,
    spawn: &mut dyn FnMut(&Step, &Path) -> bool,
    capture: &mut dyn FnMut(&Step, &Path) -> Option<Vec<u8>>,
    tell: &mut dyn FnMut(&str),
) -> bool {
    match session.work {
        Work::Commands(steps) => steps.iter().all(|step| spawn(step, root)),
        Work::Files => {
            if let Some(found) = files::check(root, &machine.home, capture) {
                listed(&found, tell)
            } else {
                tell(&format!(
                    "git cannot list the files in {}: run the gate in a git checkout, with git on PATH",
                    root.display()
                ));
                false
            }
        }
        Work::Inputs => {
            if let Some(found) = inputs::check(root, capture) {
                listed(&found, tell)
            } else {
                tell(&format!(
                    "cargo clippy cannot build {}: run cargo xtask lint to see why; or git cannot list its files: run the gate in a git checkout, with git on PATH",
                    root.display()
                ));
                false
            }
        }
        Work::Shape => match read(root) {
            Ok(workspace) => {
                let shaped = listed(&violations(&workspace), tell);
                listed(&pinned::environment(&machine.variables), tell) && shaped
            }
            Err(error) => {
                tell(&format!("cannot read the workspace in {}: {error}", root.display()));
                false
            }
        },
    }
}

fn listed<Finding: Display>(found: &[Finding], tell: &mut dyn FnMut(&str)) -> bool {
    for finding in found {
        tell(&finding.to_string());
    }
    found.is_empty()
}
