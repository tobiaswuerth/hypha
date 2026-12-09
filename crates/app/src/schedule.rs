use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use hypha_domain::answers::{Code, Failure};
use hypha_domain::drive::{Drive, SAID, SAID_AT, drive};
use hypha_domain::jobs::Yield;
use hypha_domain::kinds::Kind;
use hypha_domain::limits::PROOF_SECONDS;
use hypha_domain::policy::policy;
use hypha_domain::schedule::{
    Limits, Picture, Planning, Tick, failed, names, paused, schedule, silenced, started, still, unstarted, worker,
};
use hypha_domain::statuses::Status;
use hypha_store::{Ledger, delist, find, known, read, write};

use crate::graph::of_kind;
use crate::holds::held;
use crate::lost::reclaimed;
use crate::plan::{due, replannable};
use crate::proofs::{Check, Checked, proven};
use crate::ready::{candidates, live};
use crate::review::awaiting_review;
use crate::tidy::{Counted, items, running};
use crate::{Arguments, CLI_LEASE_SECONDS, Call, Setting};

pub trait Starter {
    fn start(&mut self, argv: &[String], folder: &Path) -> Result<(), String>;
    fn reap(&mut self);
    fn prove(&mut self, check: Check) -> Result<(), String>;
    fn proved(&mut self, folder: &Path) -> Vec<Checked>;
    fn proving(&self, folder: &Path) -> Vec<String>;
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Rounds {
    pub hypha: String,
    pub registry: PathBuf,
    pub last: BTreeMap<PathBuf, String>,
    pub counted: BTreeMap<PathBuf, Counted>,
}

pub fn round<S: Starter>(rounds: &mut Rounds, now: i64, starter: &mut S) -> Vec<String> {
    starter.reap();
    let projects = match known(&rounds.registry) {
        Ok(projects) => projects,
        Err(failure) => return vec![failure.to_string()],
    };
    let mut said = Vec::new();
    for project in projects {
        let setting = Setting {
            directory: project.clone(),
            agent: None,
            role: None,
            lease: CLI_LEASE_SECONDS,
            run_end: None,
            home: PathBuf::new(),
        };
        let counted = rounds.counted.entry(project.clone()).or_default();
        let notice = match cycle(&setting, now, &rounds.hypha, starter, counted) {
            Ok(notice) => notice,
            Err(failure) if failure.code != Code::Missing => Some(failure.to_string()),
            Err(failure) => {
                let gone = delist(&rounds.registry, &project).map_or_else(
                    |failure| failure.to_string(),
                    |_| "it is off the list of projects".to_owned(),
                );
                Some(format!("{failure}: {gone}"))
            }
        };
        let last = rounds.last.entry(project.clone()).or_default();
        if let Some(notice) = notice.filter(|notice| notice != last) {
            last.clone_from(&notice);
            said.push(format!("{}: {notice}", project.display()));
        }
    }
    said
}

pub fn cycle<S: Starter>(
    setting: &Setting,
    now: i64,
    hypha: &str,
    starter: &mut S,
    counted: &mut Counted,
) -> Result<Option<String>, Failure> {
    let site = find(&setting.directory)?;
    let (driving, rules) = read(&site, |ledger| {
        let settings = ledger.settings()?;
        Ok((drive(&settings), policy(&settings)))
    })?;
    let reclaims = attempted("the reclaim of lost runs", reclaimed(setting, now));
    if !driving.on {
        if reclaims.is_empty() {
            return Ok(None);
        }
        let notice = reclaims.join("; ");
        noted(setting, &driving, now, &notice)?;
        return Ok(Some(notice));
    }
    let limits = Limits {
        workers: driving.agents,
        runs: driving.runs,
        policy: rules,
    };
    let check = u64::try_from(driving.check_seconds).unwrap_or(u64::MAX);
    let every = PROOF_SECONDS.seconds();
    let mut said = attempted("the check of goals", proven(setting, now, check, every, starter));
    said.extend(reclaims);
    let notice = match tick(setting, now, driving.since, &limits, counted)? {
        Tick::Start(names) => launched(setting, hypha, starter, &names),
        Tick::Rest if said.is_empty() => return Ok(None),
        Tick::Rest => String::new(),
        Tick::Still(open) => still(open, &held(setting, now, &rules)?),
        Tick::Paused => paused(&limits),
        Tick::Silenced => silenced(rules.silent),
    };
    said.push(notice);
    said.retain(|line| !line.is_empty());
    let notice = said.join("; ");
    noted(setting, &driving, now, &notice)?;
    Ok(Some(notice))
}

fn attempted(step: &str, outcome: Result<Vec<String>, Failure>) -> Vec<String> {
    outcome.unwrap_or_else(|failure| vec![failed(step, &failure.to_string())])
}

pub fn tick(setting: &Setting, now: i64, since: i64, limits: &Limits, counted: &mut Counted) -> Result<Tick, Failure> {
    let site = find(&setting.directory)?;
    let policy = &limits.policy;
    read(&site, |ledger| {
        let mut picture = Picture {
            live: live(ledger, now)?,
            ready: 0,
            planning: Planning::Not,
            reviews: awaiting_review(ledger, now, policy)?.len(),
            spent: ledger.jobs_since(since)?,
            jobs: ledger.newest_job()?,
            open: ledger.nodes(&of_kind(Kind::Goal, Some(Status::Open)))?.len(),
            silent: hushed(ledger, since, policy.silent)?,
            messy: 0,
            lag: 0,
            overview: false,
            tidying: running(ledger, now)?,
            unheard: unheard(ledger, now)?,
        };
        let scout = Setting {
            agent: names(&picture, 1).into_iter().next(),
            ..setting.clone()
        };
        let call = Call::new(scout, now, 0, Arguments::default());
        picture.ready = candidates(ledger, &call.actor, now, policy)?.len();
        picture.planning = if due(ledger, &call)? {
            Planning::Due
        } else if replannable(ledger, &call)? {
            Planning::Welcome
        } else {
            Planning::Not
        };
        let slot = picture.live.len() < limits.workers;
        if slot && !picture.tidying {
            (picture.messy, picture.lag, picture.overview) = items(ledger, counted, policy)?;
        }
        Ok(schedule(&picture, limits))
    })
}

fn hushed(ledger: &Ledger<'_>, since: i64, silent: usize) -> Result<usize, Failure> {
    let most = i64::try_from(silent).unwrap_or(i64::MAX);
    Ok(ledger
        .jobs_recent(most)?
        .iter()
        .filter(|job| job.started_at >= since)
        .take_while(|job| job.result == Yield::Silent.name())
        .count())
}

fn unheard(ledger: &Ledger<'_>, now: i64) -> Result<usize, Failure> {
    let mut count = 0;
    for run in ledger.runs(now)? {
        let heard = ledger
            .agent(&run.name)?
            .is_some_and(|agent| agent.last_at >= run.started_at);
        count += usize::from(!heard);
    }
    Ok(count)
}

fn launched<S: Starter>(setting: &Setting, hypha: &str, starter: &mut S, names: &[String]) -> String {
    let mut begun = Vec::new();
    let mut said = Vec::new();
    for name in names {
        match starter.start(&worker(hypha, name), &setting.directory) {
            Ok(()) => begun.push(name.clone()),
            Err(error) => said.push(unstarted(name, &error)),
        }
    }
    if !begun.is_empty() {
        said.insert(0, started(&begun));
    }
    said.join("; ")
}

fn noted(setting: &Setting, driving: &Drive, now: i64, notice: &str) -> Result<(), Failure> {
    if driving.said == notice {
        return Ok(());
    }
    let site = find(&setting.directory)?;
    write(&site, |ledger| {
        ledger.set(SAID, notice)?;
        ledger.set(SAID_AT, &now.to_string())
    })
}
