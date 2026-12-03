mod cycles;
mod rounds;
mod ticks;

use std::error::Error;
use std::path::{Path, PathBuf};

use hypha_app::{Arguments, Call, DRIVE, Setting, Starter, perform};
use hypha_domain::kinds::Kind;
use hypha_domain::schedule::{Limits, Tick};
use hypha_domain::values::{Job, Node};
use hypha_store::{find, write};

use crate::common::seed;

fn limits(workers: usize, runs: usize) -> Limits {
    Limits { workers, runs }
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
    let job = Job {
        n: 0,
        name: "a1".to_owned(),
        profile: "work".to_owned(),
        node: "t-0001".to_owned(),
        started_at,
        ended_at: 0,
        ending: String::new(),
        result: String::new(),
    };
    write(&site, |ledger| ledger.start_job(&job))?;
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
}
