use std::cell::Cell;
use std::error::Error;

use hypha_app::{Process, reclaimed, work};
use hypha_domain::kinds::Kind;
use hypha_domain::render::jobs::taken_back;
use hypha_domain::render::runs::{LOST_AFTER_SECONDS, RUN_SECONDS};
use hypha_domain::statuses::Status;
use hypha_domain::values::Job;
use hypha_store::{Filter, Trace, find, read, write};

use super::{PID, checkpoints, kept, order, tables, task};
use crate::common::{NOW, project};

const LOST_AT: i64 = NOW + RUN_SECONDS + LOST_AFTER_SECONDS + 1;

struct Vanishing<'a> {
    setting: &'a hypha_app::Setting,
    clock: Cell<i64>,
    ended: Cell<bool>,
}

impl Process for Vanishing<'_> {
    type Child = u32;

    fn start(&self, _: &str, _: &str, _: i64, _: &[String], _: Trace) -> Result<u32, String> {
        Ok(0)
    }

    fn id(&self, _: &u32) -> u32 {
        PID
    }

    fn poll(&self, _: &mut u32) -> Result<Option<Option<i32>>, String> {
        self.clock.set(LOST_AT);
        reclaimed(self.setting, LOST_AT).map_err(|failure| failure.message)?;
        Ok(None)
    }

    fn end(&self, _: &mut u32) -> Result<(), String> {
        self.ended.set(true);
        Ok(())
    }

    fn pause(&self) {}

    fn now(&self) -> i64 {
        self.clock.get()
    }

    fn say(&self, _: &str) {}
}

fn tried_twice(setting: &hypha_app::Setting) -> Result<(), Box<dyn Error>> {
    let site = find(&setting.directory)?;
    write(&site, |ledger| {
        for (name, profile, node, result) in [
            ("a1", "work", "t-0001", "returned"),
            ("a2", "work", "t-0001", "returned"),
            ("a3", "plan", "", "planned"),
        ] {
            let started = Job::new(name, profile, node, NOW - 100);
            let job = Job {
                n: ledger.start_job(&started)?,
                ended_at: NOW - 90,
                result: result.to_owned(),
                ..started
            };
            ledger.end_job(&job)?;
        }
        Ok(())
    })?;
    Ok(())
}

#[test]
fn a_run_reclaimed_while_its_command_lived_settles_nothing_a_second_time() -> Result<(), Box<dyn Error>> {
    let setting = project("lost-settles-once")?;
    tables(&setting)?;
    tried_twice(&setting)?;
    let vanishing = Vanishing {
        setting: &setting,
        clock: Cell::new(NOW),
        ended: Cell::new(false),
    };
    let said = work(&setting, &order("a"), &vanishing)?;
    assert!(vanishing.ended.get());
    assert!(said.ends_with(&taken_back("a")), "{said}");
    let rows = kept(&setting, "t-0001")?;
    let [.., [name, _, ending, result]] = rows.as_slice() else {
        return Err("no job was kept".into());
    };
    assert_eq!((name.as_str(), result.as_str()), ("a", "lost"));
    assert!(ending.contains("before Hypha settled it"), "{ending}");
    assert_eq!(checkpoints(&setting)?.len(), 1);
    let freed = task(&setting, "t-0001")?;
    assert_eq!((freed.status, freed.claim), (Status::Open, None));
    let site = find(&setting.directory)?;
    let nodes = read(&site, |ledger| ledger.nodes(&Filter::default()))?;
    assert!(nodes.iter().all(|node| node.kind == Kind::Task), "{nodes:?}");
    Ok(())
}
