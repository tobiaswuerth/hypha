use std::path::{Path, PathBuf};
use std::time::Duration;

use hypha_app::{Check, Checked, Rounds, Starter, round};
use hypha_cli::Hosting;
use hypha_web::Pulse;
use process_wrap::std::ChildWrapper;

use crate::launch::{started, this};
use crate::proving::{Proving, ended, of, proving};
use crate::{announce, entropy, now};

#[derive(Debug, Default)]
struct Fleet {
    children: Vec<Box<dyn ChildWrapper>>,
    checks: Vec<Proving>,
}

impl Starter for Fleet {
    fn start(&mut self, argv: &[String], folder: &Path) -> Result<(), String> {
        started(argv, folder).map(|child| self.children.push(child))
    }

    fn reap(&mut self) {
        self.children.retain_mut(|child| matches!(child.try_wait(), Ok(None)));
    }

    fn prove(&mut self, check: Check) -> Result<(), String> {
        proving(check).map(|running| self.checks.push(running))
    }

    fn proved(&mut self, folder: &Path) -> Vec<Checked> {
        ended(&mut self.checks, folder)
    }

    fn proving(&self, folder: &Path) -> Vec<String> {
        of(&self.checks, folder)
    }
}

pub fn pulse(hosting: &Hosting, registry: PathBuf) -> Pulse {
    let mut rounds = Rounds {
        hypha: this(),
        registry,
        ..Rounds::default()
    };
    let mut fleet = Fleet::default();
    let beat = move || {
        for said in round(&mut rounds, now(), entropy(), &mut fleet) {
            announce(&format!("hypha serve: {said}\n"));
        }
    };
    Pulse {
        every: Duration::from_secs(hosting.every),
        beat: Box::new(beat),
    }
}
