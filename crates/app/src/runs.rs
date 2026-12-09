use hypha_domain::answers::{Code, Failure};
use hypha_domain::fields::caller;
use hypha_domain::limits::PLAN_SECONDS;
use hypha_domain::planning::{PLAN, extended};
use hypha_domain::render::runs::{RUN_SECONDS, busy, deadline, ended, out_of_time, running, stopped};
use hypha_domain::values::Run;
use hypha_store::{Ledger, Trace, busy as busy_store, find, write};

use crate::Setting;

pub const BEAT_MILLISECONDS: u64 = 1_000;

pub trait Process {
    type Child;

    fn start(&self, name: &str, role: &str, ends: i64, command: &[String], trace: Trace)
    -> Result<Self::Child, String>;
    fn id(&self, child: &Self::Child) -> u32;
    fn poll(&self, child: &mut Self::Child) -> Result<Option<Option<i32>>, String>;
    fn end(&self, child: &mut Self::Child) -> Result<(), String>;
    fn pause(&self);
    fn now(&self) -> i64;
    fn say(&self, text: &str);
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

pub fn beat(setting: &Setting, name: &str, now: i64) -> Result<bool, Failure> {
    let site = find(&setting.directory)?;
    let stop = write(&site, |ledger| {
        ledger.renew(name, 0, setting.lease_until(now))?;
        if let Some(held) = ledger.lease(PLAN)?.filter(|held| held.owner == name) {
            let plan = PLAN_SECONDS.seconds();
            ledger.take_lease(&extended(&held, now, plan), now)?;
        }
        ledger.beat_run(name, now.saturating_add(RUN_SECONDS))
    })?;
    Ok(stop.unwrap_or(true))
}

pub fn attach(setting: &Setting, name: &str, pid: u32) -> Result<(), Failure> {
    let site = find(&setting.directory)?;
    write(&site, |ledger| ledger.attach_run(name, pid))?;
    Ok(())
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

pub struct Watch<'a> {
    pub setting: &'a Setting,
    pub name: &'a str,
    pub started_at: i64,
    pub minutes: u32,
}

pub fn watch<P: Process>(watched: &Watch<'_>, child: &mut P::Child, process: &P) -> Result<String, Failure> {
    let Watch { setting, name, .. } = *watched;
    let until = deadline(watched.started_at, watched.minutes);
    let site = find(&setting.directory)?;
    let mut landed = process.now();
    loop {
        if let Some(code) = process.poll(child).map_err(unwatched)? {
            return Ok(ended(name, code));
        }
        let now = process.now();
        if now >= until {
            process.end(child).map_err(unwatched)?;
            return Ok(out_of_time(name, watched.minutes));
        }
        let beaten = beat(setting, name, now);
        let missed = |failure: &Failure| busy_store(&site, failure) && now < landed.saturating_add(RUN_SECONDS);
        if !beaten.as_ref().is_err_and(missed) {
            if beaten? {
                process.end(child).map_err(unwatched)?;
                return Ok(stopped(name));
            }
            landed = now;
        }
        process.pause();
    }
}

pub fn unwatched(mut error: String) -> Failure {
    error.insert_str(0, "the command did not start or could not be watched: ");
    error.push_str(": check that it is installed and on PATH");
    Failure::new(Code::Protocol, error)
}
