use std::path::{Path, PathBuf};
use std::time::Duration;

use hypha_app::{Rounds, Starter, Trace, round};
use hypha_cli::Hosting;
use hypha_web::Pulse;
use process_wrap::std::ChildWrapper;

use crate::launch::{started, this};
use crate::proving::proved;
use crate::{announce, now};

#[derive(Debug, Default)]
struct Fleet {
    children: Vec<Box<dyn ChildWrapper>>,
}

impl Starter for Fleet {
    fn start(&mut self, argv: &[String], folder: &Path) -> Result<(), String> {
        started(argv, folder).map(|child| self.children.push(child))
    }

    fn reap(&mut self) {
        self.children.retain_mut(|child| matches!(child.try_wait(), Ok(None)));
    }

    fn prove(&mut self, argv: &[String], folder: &Path, log: Trace, seconds: u64) -> Result<Option<i32>, String> {
        proved(argv, folder, log, seconds)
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
        for said in round(&mut rounds, now(), &mut fleet) {
            announce(&format!("hypha serve: {said}\n"));
        }
    };
    Pulse {
        every: Duration::from_secs(hosting.every),
        beat: Box::new(beat),
    }
}
