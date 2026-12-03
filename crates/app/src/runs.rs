use hypha_domain::answers::{Code, Failure};
use hypha_domain::fields::caller;
use hypha_domain::render::runs::{RUN_SECONDS, busy, ended, running, stopped};
use hypha_domain::values::Run;
use std::path::Path;

use hypha_store::{Ledger, find, read, write};

use crate::Setting;

pub const BEAT_MILLISECONDS: u64 = 1_000;

pub trait Process {
    type Child;

    fn start(&self, name: &str, command: &[String]) -> Result<Self::Child, String>;
    fn poll(&self, child: &mut Self::Child) -> Result<Option<Option<i32>>, String>;
    fn end(&self, child: &mut Self::Child) -> Result<(), String>;
    fn pause(&self);
    fn now(&self) -> i64;
    fn say(&self, text: &str);
}

pub fn supervise<P: Process>(
    setting: &Setting,
    name: &str,
    command: &[String],
    process: &P,
) -> Result<String, Failure> {
    process.say(&begin(setting, name, &command.join(" "), process.now())?);
    let outcome = process
        .start(name, command)
        .map_err(unwatched)
        .and_then(|mut child| watch(setting, name, &mut child, process));
    finish(setting, name)?;
    outcome
}

pub fn begin(setting: &Setting, name: &str, command: &str, now: i64) -> Result<String, Failure> {
    caller(name)?;
    let site = find(&setting.directory)?;
    let run = Run {
        name: name.to_owned(),
        command: command.to_owned(),
        started_at: now,
        until: now.saturating_add(RUN_SECONDS),
        stop: false,
    };
    write(&site, |ledger| {
        free(ledger, name, now)?;
        ledger.start_run(&run, now)?;
        Ok(running(name, command))
    })
}

pub fn vacant(directory: &Path, name: &str, now: i64) -> Result<(), Failure> {
    let site = find(directory)?;
    read(&site, |ledger| free(ledger, name, now))
}

pub fn beat(setting: &Setting, name: &str, now: i64) -> Result<bool, Failure> {
    let site = find(&setting.directory)?;
    let stop = write(&site, |ledger| ledger.beat_run(name, now.saturating_add(RUN_SECONDS)))?;
    Ok(stop.unwrap_or(true))
}

pub fn finish(setting: &Setting, name: &str) -> Result<(), Failure> {
    let site = find(&setting.directory)?;
    write(&site, |ledger| ledger.end_run(name))?;
    Ok(())
}

fn free(ledger: &Ledger<'_>, name: &str, now: i64) -> Result<(), Failure> {
    match ledger.runs(now)?.iter().find(|run| run.name == name) {
        Some(held) => Err(Failure::new(Code::Exists, busy(held, now))),
        None => Ok(()),
    }
}

pub fn watch<P: Process>(setting: &Setting, name: &str, child: &mut P::Child, process: &P) -> Result<String, Failure> {
    loop {
        if let Some(code) = process.poll(child).map_err(unwatched)? {
            return Ok(ended(name, code));
        }
        if beat(setting, name, process.now())? {
            process.end(child).map_err(unwatched)?;
            return Ok(stopped(name));
        }
        process.pause();
    }
}

pub fn unwatched(mut error: String) -> Failure {
    error.insert_str(0, "the command did not start or could not be watched: ");
    error.push_str(": check that it is installed and on PATH");
    Failure::new(Code::Protocol, error)
}
