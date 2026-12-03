use std::path::Path;

use hypha_domain::answers::Failure;
use hypha_domain::schedule::{Limits, Picture, Tick, failed, paused, schedule, slots, started, unstarted, worker};
use hypha_store::{find, read};

use crate::plan::plannable;
use crate::ready::candidates;
use crate::{Arguments, Call, Setting};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Schedule {
    pub workers: usize,
    pub runs: usize,
    pub since: i64,
    pub hypha: String,
    pub command: Vec<String>,
}

pub trait Starter {
    fn start(&mut self, argv: &[String], folder: &Path) -> Result<(), String>;
    fn reap(&mut self);
}

pub fn cycle<S: Starter>(
    setting: &Setting,
    now: i64,
    plan: &Schedule,
    starter: &mut S,
    last: &mut String,
) -> Option<String> {
    starter.reap();
    let limits = Limits {
        workers: plan.workers,
        runs: plan.runs,
    };
    match tick(setting, now, plan.since, &limits) {
        Ok(Tick::Start(names)) => {
            last.clear();
            Some(launched(setting, plan, starter, &names))
        }
        Ok(Tick::Rest) => None,
        Ok(Tick::Paused) => noticed(last, paused(&limits)),
        Err(failure) => noticed(last, failed(&failure.to_string())),
    }
}

pub fn tick(setting: &Setting, now: i64, since: i64, limits: &Limits) -> Result<Tick, Failure> {
    let site = find(&setting.directory)?;
    read(&site, |ledger| {
        let live: Vec<String> = ledger.runs(now)?.into_iter().map(|run| run.name).collect();
        let free = slots(limits.workers).into_iter().find(|name| !live.contains(name));
        let scout = Setting {
            agent: free,
            ..setting.clone()
        };
        let call = Call::new(scout, now, 0, Arguments::default());
        let ready = candidates(ledger, &call.actor, now)?.len();
        let picture = Picture {
            plannable: plannable(ledger, &call, ready)?,
            spent: ledger.jobs_since(since)?,
            ready,
            live,
        };
        Ok(schedule(&picture, limits))
    })
}

fn launched<S: Starter>(setting: &Setting, plan: &Schedule, starter: &mut S, names: &[String]) -> String {
    let mut begun = Vec::new();
    let mut said = String::new();
    for name in names {
        match starter.start(&worker(&plan.hypha, name, &plan.command), &setting.directory) {
            Ok(()) => begun.push(name.clone()),
            Err(error) => said.push_str(&unstarted(name, &error)),
        }
    }
    if begun.is_empty() {
        return said;
    }
    started(&begun) + &said
}

fn noticed(last: &mut String, notice: String) -> Option<String> {
    if notice == *last {
        return None;
    }
    last.clone_from(&notice);
    Some(notice)
}
