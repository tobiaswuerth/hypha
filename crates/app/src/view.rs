use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use hypha_domain::answers::Failure;
use hypha_domain::audit::Concern;
use hypha_domain::decisions::Deciding;
use hypha_domain::drive::{Drive, drive};
use hypha_domain::kinds::Kind;
use hypha_domain::planning::PLAN;
use hypha_domain::policy::{Policy, policy};
use hypha_domain::relations::RELATIONS;
use hypha_domain::render::agenda::Blocked;
use hypha_domain::states::TaskState;
use hypha_domain::statuses::Status;
use hypha_domain::values::{Agent, Change, Checkpoint, Job, Lease, Link, Node, Run};
use hypha_domain::work::last_checkpoint;
use hypha_store::{Filter, Ledger, Site, Traced, find, read, read_trace};

use crate::decide::awaiting;
use crate::graph::of_kind;
use crate::ready::{blocked, candidates_in};
use crate::roles::role_of;
use crate::states::states;
use crate::survey::concerns;
use crate::table::Context;
use crate::verbs::show::SHOW;
use crate::{Arguments, CLI_LEASE_SECONDS, Call, HUMAN, Setting};

pub const MOST_CHANGES: i64 = 200;
pub const MOST_JOBS: i64 = 100;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Running {
    pub run: Run,
    pub minutes: u32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Snapshot {
    pub project: PathBuf,
    pub store: PathBuf,
    pub now: i64,
    pub seq: i64,
    pub nodes: Vec<Node>,
    pub links: Vec<Link>,
    pub agents: Vec<Agent>,
    pub checkpoints: Vec<Checkpoint>,
    pub changes: Vec<Change>,
    pub ready: Vec<String>,
    pub states: BTreeMap<String, TaskState>,
    pub blocked: Vec<Blocked>,
    pub concerns: Vec<Concern>,
    pub planner: Option<Lease>,
    pub runs: Vec<Running>,
    pub jobs: Vec<Job>,
    pub deciding: Vec<Deciding>,
    pub drive: Drive,
    pub policy: Policy,
    pub spent: usize,
}

pub fn snapshot(directory: &Path, now: i64) -> Result<Snapshot, Failure> {
    let site = find(directory)?;
    read(&site, |ledger| {
        let seq = ledger.newest()?;
        let mut changes = ledger.changes(seq.saturating_sub(MOST_CHANGES))?;
        changes.reverse();
        let settings = ledger.settings()?;
        let (driving, rules) = (drive(&settings), policy(&settings));
        let states = states(ledger, now, &rules)?;
        let ready = candidates_in(ledger, HUMAN, now, &states)?;
        Ok(Snapshot {
            project: site.project.clone(),
            store: site.store.clone(),
            now,
            seq,
            nodes: ledger.nodes(&Filter::default())?,
            links: links(ledger)?,
            agents: ledger.agents()?,
            checkpoints: checkpoints(ledger)?,
            changes,
            ready: ready.into_iter().map(|candidate| candidate.task.id).collect(),
            states,
            blocked: blocked(ledger)?,
            concerns: concerns(ledger, HUMAN, now)?,
            planner: ledger.lease(PLAN)?,
            runs: running(&site, ledger, now)?,
            jobs: ledger.jobs_recent(MOST_JOBS)?,
            deciding: awaiting(ledger, &rules)?,
            spent: ledger.jobs_since(driving.since)?,
            drive: driving,
            policy: rules,
        })
    })
}

pub fn detail(directory: &Path, id: &str, now: i64) -> Result<String, Failure> {
    let site = find(directory)?;
    let setting = Setting {
        directory: directory.to_path_buf(),
        agent: None,
        role: None,
        lease: CLI_LEASE_SECONDS,
        run_end: None,
        home: PathBuf::new(),
    };
    let asked = Arguments::default().with("id", id).with("provenance", true);
    let call = Call::new(setting, now, 0, asked);
    let context = Context {
        call: &call,
        site: &site,
        delta: None,
    };
    read(&site, |ledger| (SHOW.run)(ledger, &context))
}

fn links(ledger: &Ledger<'_>) -> Result<Vec<Link>, Failure> {
    let mut links = Vec::new();
    for relation in RELATIONS {
        links.extend(ledger.links_by(relation)?);
    }
    Ok(links)
}

fn running(site: &Site, ledger: &Ledger<'_>, now: i64) -> Result<Vec<Running>, Failure> {
    let mut running = Vec::new();
    for run in ledger.runs(now)? {
        let minutes = match ledger.live_job(&run.name)? {
            Some(job) => role_of(site, &job.profile)?.minutes,
            None => 0,
        };
        running.push(Running { run, minutes });
    }
    Ok(running)
}

fn checkpoints(ledger: &Ledger<'_>) -> Result<Vec<Checkpoint>, Failure> {
    let mut last = Vec::new();
    for task in ledger.nodes(&of_kind(Kind::Task, Some(Status::Claimed)))? {
        last.extend(last_checkpoint(&ledger.checkpoints(&task.id)?).cloned());
    }
    Ok(last)
}

pub fn trace(directory: &Path, job: i64, from: u64) -> Result<Traced, Failure> {
    read_trace(&find(directory)?, job, from)
}
