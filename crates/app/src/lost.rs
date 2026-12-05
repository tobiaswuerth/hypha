use hypha_domain::answers::Failure;
use hypha_domain::jobs::{Yield, ending};
use hypha_domain::planning::PLAN;
use hypha_domain::render::jobs::{LOST_HOW, REMAINING, reclaimed as said, unfinished};
use hypha_domain::render::runs::LOST_AFTER_SECONDS;
use hypha_domain::values::Job;
use hypha_store::{Ledger, Site, find, read, write};

use crate::checks::checked as typed;
use crate::table::Context;
use crate::verbs::conclude::CONCLUDE;
use crate::{Arguments, Call, Setting};

pub fn release(site: &Site, call: &Call, id: &str, how: &str) -> Result<(), Failure> {
    write(site, |ledger| free(ledger, site, call, id, how))
}

fn free(ledger: &mut Ledger<'_>, site: &Site, call: &Call, id: &str, how: &str) -> Result<(), Failure> {
    let arguments = Arguments::default()
        .with("task", id)
        .with("release", true)
        .with("remaining", REMAINING)
        .with("uncertain", unfinished(how));
    let release = Call {
        arguments: typed(&CONCLUDE, &arguments)?,
        ..call.clone()
    };
    let context = Context {
        call: &release,
        site,
        delta: None,
    };
    (CONCLUDE.run)(ledger, &context)?;
    Ok(())
}

pub fn reclaimed(setting: &Setting, now: i64) -> Result<Vec<String>, Failure> {
    let site = find(&setting.directory)?;
    let before = now.saturating_sub(LOST_AFTER_SECONDS);
    let lost = read(&site, |ledger| ledger.lapsed_runs(before))?;
    let mut told = Vec::new();
    for run in lost {
        told.extend(reclaim(&site, setting, &run.name, now)?);
    }
    Ok(told)
}

pub fn reclaim(site: &Site, setting: &Setting, name: &str, now: i64) -> Result<Option<String>, Failure> {
    let worker = Setting {
        agent: Some(name.to_owned()),
        role: None,
        ..setting.clone()
    };
    let call = Call::new(worker, now, 0, Arguments::default());
    let before = now.saturating_sub(LOST_AFTER_SECONDS);
    write(site, |ledger| {
        if !ledger.lapsed_runs(before)?.iter().any(|run| run.name == name) {
            return Ok(None);
        }
        let mut freed = Vec::new();
        for task in ledger.claims(name)? {
            free(ledger, site, &call, &task.id, LOST_HOW)?;
            freed.push(task.id);
        }
        let planning = end(ledger, name, now)?;
        Ok(Some(said(name, &freed, planning)))
    })
}

fn end(ledger: &mut Ledger<'_>, name: &str, now: i64) -> Result<bool, Failure> {
    let planning = ledger.drop_lease(PLAN, name)?;
    if let Some(job) = ledger.live_job(name)? {
        let ended = Job {
            ended_at: now,
            ending: ending(LOST_HOW),
            result: Yield::Lost.name().to_owned(),
            ..job
        };
        ledger.end_job(&ended)?;
    }
    ledger.end_run(name)?;
    Ok(planning)
}
