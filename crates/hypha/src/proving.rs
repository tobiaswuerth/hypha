use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use hypha_app::{Check, Checked, Halt};
use process_wrap::std::{ChildWrapper, CommandWrap, KillOnDrop};

use crate::launch::{told, windowless};
use crate::supervise::contain;
use crate::{AGENT, ROLE, RUN_END, now};

#[derive(Debug)]
pub struct Proving {
    folder: PathBuf,
    goal: String,
    command: String,
    child: Box<dyn ChildWrapper>,
    until: i64,
}

pub fn proving(check: Check) -> Result<Proving, String> {
    let program = check.argv.first().map_or("", String::as_str);
    let errors = check.log.twin().map_err(told())?;
    let mut started = Command::new(program);
    started
        .args(check.argv.get(1..).unwrap_or_default())
        .current_dir(&check.folder)
        .env_remove(AGENT)
        .env_remove(ROLE)
        .env_remove(RUN_END)
        .stdin(Stdio::null())
        .stdout(Stdio::from(check.log.file))
        .stderr(Stdio::from(errors));
    let mut wrapped = CommandWrap::from(started);
    contain(&mut wrapped);
    windowless(&mut wrapped);
    let child = wrapped.wrap(KillOnDrop).spawn().map_err(told())?;
    Ok(Proving {
        folder: check.folder,
        goal: check.goal,
        command: check.command,
        child,
        until: now().saturating_add(i64::try_from(check.seconds).unwrap_or(i64::MAX)),
    })
}

pub fn of(checks: &[Proving], folder: &Path) -> Vec<String> {
    checks
        .iter()
        .filter(|check| check.folder == folder)
        .map(|check| check.goal.clone())
        .collect()
}

pub fn ended(checks: &mut Vec<Proving>, folder: &Path) -> Vec<Checked> {
    let mut kept = Vec::new();
    let mut finished = Vec::new();
    for mut check in checks.drain(..) {
        let state = if check.folder == folder {
            looked(&mut check)
        } else {
            Ok(State::Running)
        };
        if matches!(state, Ok(State::Running)) {
            kept.push(check);
            continue;
        }
        finished.push(Checked {
            goal: check.goal,
            command: check.command,
            ending: state.map(State::halt),
        });
    }
    *checks = kept;
    finished
}

enum State {
    Running,
    Exited(Option<i32>),
    Late,
}

impl State {
    fn halt(self) -> Halt {
        match self {
            Self::Exited(code) => code.map_or(Halt::Signal, Halt::Code),
            Self::Running | Self::Late => Halt::Late,
        }
    }
}

fn looked(check: &mut Proving) -> Result<State, String> {
    let status = leader(check.child.as_mut()).try_wait().map_err(told())?;
    if let Some(ended) = status {
        drop(check.child.kill());
        return Ok(State::Exited(ended.code()));
    }
    if now() < check.until {
        return Ok(State::Running);
    }
    check.child.kill().map_err(told())?;
    Ok(State::Late)
}

fn depth(child: &dyn ChildWrapper) -> usize {
    let mut level = child;
    let mut depth = 0;
    while !std::ptr::addr_eq(level.inner(), level) {
        level = level.inner();
        depth += 1;
    }
    depth
}

fn leader(child: &mut dyn ChildWrapper) -> &mut dyn ChildWrapper {
    let mut level = child;
    for _ in 0..depth(level) {
        level = level.inner_mut();
    }
    level
}
