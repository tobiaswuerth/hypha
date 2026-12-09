use std::cell::{Cell, RefCell};
use std::error::Error;
use std::sync::mpsc::{self, Sender};
use std::thread::{self, JoinHandle};

use hypha_app::{Process, reclaimed, work};
use hypha_domain::answers::Failure;
use hypha_domain::kinds::Kind;
use hypha_domain::render::jobs::taken_back;
use hypha_domain::render::runs::{LOST_AFTER_SECONDS, RUN_SECONDS};
use hypha_domain::statuses::Status;
use hypha_domain::values::Job;
use hypha_store::{Filter, Site, Trace, busy, find, read, write};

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

fn tried_once(setting: &hypha_app::Setting) -> Result<(), Box<dyn Error>> {
    let site = find(&setting.directory)?;
    write(&site, |ledger| {
        for (name, profile, node, result) in [("a1", "work", "t-0001", "returned"), ("a2", "plan", "", "planned")] {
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
    tried_once(&setting)?;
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

type Holder = (Sender<()>, JoinHandle<Result<(), Failure>>);

struct Crowded<'a> {
    site: &'a Site,
    late: i64,
    clock: Cell<i64>,
    polls: Cell<u32>,
    holder: RefCell<Option<Holder>>,
}

impl Crowded<'_> {
    fn hold(&self) -> Result<(), String> {
        let (held, holding) = mpsc::channel();
        let (release, released) = mpsc::channel::<()>();
        let site = self.site.clone();
        let handle = thread::spawn(move || {
            write(&site, |_| {
                held.send(()).unwrap_or_default();
                released.recv().unwrap_or_default();
                Ok(())
            })
        });
        holding.recv().map_err(|error| error.to_string())?;
        *self.holder.borrow_mut() = Some((release, handle));
        Ok(())
    }

    fn release(&self) -> Result<(), String> {
        let Some((release, handle)) = self.holder.borrow_mut().take() else {
            return Ok(());
        };
        release.send(()).unwrap_or_default();
        let held = handle
            .join()
            .map_err(|_| "the holder of the store stopped".to_owned())?;
        held.map_err(|failure| failure.message)
    }
}

impl Process for Crowded<'_> {
    type Child = u32;

    fn start(&self, _: &str, _: &str, _: i64, _: &[String], _: Trace) -> Result<u32, String> {
        Ok(0)
    }

    fn id(&self, _: &u32) -> u32 {
        PID
    }

    fn poll(&self, _: &mut u32) -> Result<Option<Option<i32>>, String> {
        let polls = self.polls.get() + 1;
        self.polls.set(polls);
        if polls == 1 {
            self.hold()?;
            self.clock.set(self.late);
        }
        if polls == 2 {
            self.release()?;
        }
        Ok((polls == 3).then_some(Some(0)))
    }

    fn end(&self, _: &mut u32) -> Result<(), String> {
        Ok(())
    }

    fn pause(&self) {}

    fn now(&self) -> i64 {
        self.clock.get()
    }

    fn say(&self, _: &str) {}
}

fn crowded(site: &Site, late: i64) -> Crowded<'_> {
    Crowded {
        site,
        late,
        clock: Cell::new(NOW),
        polls: Cell::new(0),
        holder: RefCell::new(None),
    }
}

#[test]
fn a_beat_that_finds_the_store_busy_is_skipped_and_the_agent_works_on() -> Result<(), Box<dyn Error>> {
    let setting = project("lost-beat-busy")?;
    tables(&setting)?;
    let site = find(&setting.directory)?;
    let crowded = crowded(&site, NOW + RUN_SECONDS - 1);
    let said = work(&setting, &order("a"), &crowded);
    crowded.release()?;
    assert_eq!(crowded.polls.get(), 3, "{said:?}");
    said?;
    Ok(())
}

#[test]
fn beats_that_find_the_store_busy_for_the_life_of_a_run_record_end_the_watch() -> Result<(), Box<dyn Error>> {
    let setting = project("lost-beat-gone")?;
    tables(&setting)?;
    let site = find(&setting.directory)?;
    let crowded = crowded(&site, NOW + RUN_SECONDS);
    let said = work(&setting, &order("a"), &crowded);
    crowded.release()?;
    assert_eq!(crowded.polls.get(), 1, "{said:?}");
    let failure = said.err().ok_or("the watch outlived a run record without a beat")?;
    assert!(busy(&site, &failure), "{failure:?}");
    Ok(())
}
