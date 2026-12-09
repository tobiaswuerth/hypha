mod cycles;
mod filling;
mod lost;
mod pacing;
mod policy;
mod proofs;
mod rounds;
mod standing;
mod ticks;
mod tidying;
mod waiting;

use std::error::Error;
use std::io::Write;
use std::path::{Path, PathBuf};

use hypha_app::{Arguments, Call, Check, Checked, DRIVE, Halt, Setting, Starter, UPDATE, perform};
use hypha_domain::kinds::Kind;
use hypha_domain::policy::USUAL;
use hypha_domain::schedule::{Limits, Tick};
use hypha_domain::values::{Job, Node};
use hypha_store::{find, write};

use crate::common::seed;

fn limits(workers: usize, runs: usize) -> Limits {
    Limits {
        workers,
        runs,
        policy: USUAL,
    }
}

fn start(names: &[&str]) -> Tick {
    Tick::Start(names.iter().map(|name| (*name).to_owned()).collect())
}

fn task(setting: &Setting, id: &str) -> Result<(), Box<dyn Error>> {
    seed(setting, Node::new(id, Kind::Task, "Parse tables"), "human")
}

fn goal(setting: &Setting, id: &str) -> Result<(), Box<dyn Error>> {
    seed(setting, Node::new(id, Kind::Goal, "Cut the import time"), "human")
}

fn ran(setting: &Setting, started_at: i64) -> Result<(), Box<dyn Error>> {
    let site = find(&setting.directory)?;
    write(&site, |ledger| {
        ledger.start_job(&Job::new("a1", "work", "t-0001", started_at))
    })?;
    Ok(())
}

fn driven(setting: &Setting, now: i64, agents: i64, runs: i64) -> Result<String, Box<dyn Error>> {
    let arguments = Arguments::default()
        .with("command", "agent {brief}")
        .with("agents", agents)
        .with("runs", runs)
        .with("start", true);
    Ok(perform(&DRIVE, &Call::new(setting.clone(), now, 3, arguments))?)
}

#[derive(Default)]
struct Fleet {
    started: Vec<(Vec<String>, PathBuf)>,
    reaped: usize,
    broken: bool,
    proved: Vec<(String, PathBuf)>,
    exit: Option<i32>,
    says: String,
    unprovable: bool,
    unwatchable: bool,
    limit: u64,
    meanwhile: Option<Call>,
    ended: Vec<Checked>,
    running: Vec<String>,
}

impl Starter for Fleet {
    fn start(&mut self, argv: &[String], folder: &Path) -> Result<(), String> {
        if self.broken && argv.contains(&"a2".to_owned()) {
            return Err("no such program".to_owned());
        }
        self.started.push((argv.to_vec(), folder.to_path_buf()));
        Ok(())
    }

    fn reap(&mut self) {
        self.reaped += 1;
    }

    fn prove(&mut self, mut check: Check) -> Result<(), String> {
        if self.unprovable {
            return Err("no such program".to_owned());
        }
        self.limit = check.seconds;
        self.proved.push((check.argv.join(" "), check.folder.clone()));
        check
            .log
            .file
            .write_all(self.says.as_bytes())
            .map_err(|error| error.to_string())?;
        let ending = if self.unwatchable {
            Err("the handle broke".to_owned())
        } else {
            Ok(self.exit.map_or(Halt::Late, Halt::Code))
        };
        self.ended.push(Checked {
            goal: check.goal,
            command: check.command,
            ending,
        });
        if let Some(call) = self.meanwhile.take() {
            perform(&UPDATE, &call).map_err(|failure| failure.message)?;
        }
        Ok(())
    }

    fn proved(&mut self, _: &Path) -> Vec<Checked> {
        std::mem::take(&mut self.ended)
    }

    fn proving(&self, _: &Path) -> Vec<String> {
        self.running.clone()
    }
}
