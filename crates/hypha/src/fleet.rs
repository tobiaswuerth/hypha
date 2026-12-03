use std::path::Path;
use std::process::Child;
use std::time::Duration;

use hypha_app::{CLI_LEASE_SECONDS, Schedule, Starter, cycle};
use hypha_cli::Hosting;
use hypha_web::Pulse;

use crate::launch::{started, this};
use crate::{announce, now, setting};

#[derive(Debug, Default)]
struct Fleet {
    children: Vec<Child>,
}

impl Starter for Fleet {
    fn start(&mut self, argv: &[String], folder: &Path) -> Result<(), String> {
        started(argv, folder).map(|child| self.children.push(child))
    }

    fn reap(&mut self) {
        self.children.retain_mut(|child| matches!(child.try_wait(), Ok(None)));
    }
}

pub fn pulse(hosting: &Hosting) -> Option<Pulse> {
    if hosting.command.is_empty() {
        return None;
    }
    let setting = setting(CLI_LEASE_SECONDS);
    let plan = Schedule {
        workers: count(hosting.workers),
        runs: count(hosting.runs),
        since: now(),
        hypha: this(),
        command: hosting.command.clone(),
    };
    let mut fleet = Fleet::default();
    let mut last = String::new();
    let beat = move || {
        if let Some(said) = cycle(&setting, now(), &plan, &mut fleet, &mut last) {
            announce(&said);
        }
    };
    Some(Pulse {
        every: Duration::from_secs(hosting.every),
        beat: Box::new(beat),
    })
}

fn count(number: u64) -> usize {
    usize::try_from(number).unwrap_or(usize::MAX)
}
