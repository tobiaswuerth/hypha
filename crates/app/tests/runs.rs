mod common;

use std::cell::{Cell, RefCell};
use std::error::Error;

use common::{NOW, claim, named, project, seed};
use hypha_app::{Arguments, Call, Process, STOP, Setting, beat, begin, finish, perform, snapshot, supervise, vacant};
use hypha_domain::answers::{Code, Failure};
use hypha_domain::kinds::Kind;
use hypha_domain::render::runs::RUN_SECONDS;
use hypha_domain::values::Node;
use hypha_store::{find, read};

fn stop(setting: &Setting, name: &str, now: i64) -> Result<String, Failure> {
    let arguments = Arguments::default().with("name", name);
    perform(&STOP, &Call::new(setting.clone(), now, 3, arguments))
}

#[test]
fn a_run_holds_its_name_until_it_finishes() -> Result<(), Box<dyn Error>> {
    let setting = project("run-name")?;
    assert_eq!(
        begin(&setting, "a", "claude --model haiku", NOW)?,
        "running a: claude --model haiku (hypha stop a ends it)\n"
    );
    let busy = begin(&setting, "a", "claude", NOW + 5).err().ok_or("ran twice")?;
    assert_eq!(busy.code, Code::Exists);
    assert_eq!(
        busy.message,
        "a runs already: claude --model haiku, started just now: hypha stop a ends it, or pick another name"
    );
    assert!(!beat(&setting, "a", NOW + 10)?);
    finish(&setting, "a")?;
    let absent = stop(&setting, "a", NOW + 20).err().ok_or("stopped a run that ended")?;
    assert_eq!(absent.code, Code::Missing);
    assert_eq!(absent.message, "no run of a: hypha run a -- <command> starts one");
    assert!(begin(&setting, "a", "claude", NOW + 30)?.starts_with("running a: claude"));
    Ok(())
}

#[test]
fn stop_asks_a_live_run_to_end_and_its_next_beat_hears_it() -> Result<(), Box<dyn Error>> {
    let setting = project("run-stop")?;
    begin(&setting, "a", "claude", NOW)?;
    assert_eq!(
        stop(&setting, "a", NOW + 5)?,
        "asked a's run to stop: hypha run ends its command within seconds\n"
    );
    assert!(beat(&setting, "a", NOW + 6)?);
    Ok(())
}

#[test]
fn a_run_that_stopped_beating_gives_its_name_up_and_one_whose_record_is_gone_stops() -> Result<(), Box<dyn Error>> {
    let setting = project("run-stale")?;
    begin(&setting, "a", "claude", NOW)?;
    let stale = stop(&setting, "a", NOW + RUN_SECONDS)
        .err()
        .ok_or("stopped a stale run")?;
    assert_eq!(stale.code, Code::Missing);
    assert!(begin(&setting, "a", "codex", NOW + RUN_SECONDS)?.starts_with("running a: codex"));
    finish(&setting, "a")?;
    assert!(beat(&setting, "a", NOW + RUN_SECONDS + 1)?);
    Ok(())
}

#[test]
fn a_run_takes_a_name_an_agent_may_act_under() -> Result<(), Box<dyn Error>> {
    let setting = project("run-all")?;
    let refused = begin(&setting, "all", "claude", NOW).err().ok_or("ran as all")?;
    assert_eq!(refused.code, Code::Argument);
    Ok(())
}

#[test]
fn stopping_a_run_leaves_the_claims_of_its_agent_to_their_leases() -> Result<(), Box<dyn Error>> {
    let setting = project("run-claims")?;
    seed(&setting, Node::new("t-0001", Kind::Task, "Parse tables"), "human")?;
    claim(&setting, "t-0001", "a", 0, NOW + 900)?;
    begin(&setting, "a", "claude", NOW)?;
    let by_b = Call {
        arguments: Arguments::default().with("name", "a"),
        ..named(&setting, "b", NOW + 5)
    };
    assert!(perform(&STOP, &by_b)?.starts_with("asked a's run to stop"));
    assert!(beat(&setting, "a", NOW + 6)?);
    finish(&setting, "a")?;
    let site = find(&setting.directory)?;
    let task = read(&site, |ledger| ledger.node("t-0001"))?.ok_or("no task")?;
    assert_eq!(
        task.claim.map(|held| (held.owner, held.lease_until)),
        Some(("a".to_owned(), NOW + 900))
    );
    Ok(())
}

struct Fake {
    setting: Setting,
    lasts: Option<u32>,
    stops: bool,
    starts: bool,
    clock: Cell<i64>,
    ended: Cell<bool>,
    said: RefCell<Vec<String>>,
}

impl Process for Fake {
    type Child = u32;

    fn start(&self, name: &str, _command: &[String]) -> Result<u32, String> {
        if !self.starts {
            return Err("no such program".to_owned());
        }
        if self.stops {
            stop(&self.setting, name, self.now()).map_err(|failure| failure.message)?;
        }
        Ok(0)
    }

    fn poll(&self, child: &mut u32) -> Result<Option<Option<i32>>, String> {
        *child += 1;
        Ok((Some(*child) == self.lasts).then_some(Some(3)))
    }

    fn end(&self, _child: &mut u32) -> Result<(), String> {
        self.ended.set(true);
        Ok(())
    }

    fn pause(&self) {
        self.clock.set(self.clock.get() + 1);
    }

    fn now(&self) -> i64 {
        self.clock.get()
    }

    fn say(&self, text: &str) {
        self.said.borrow_mut().push(text.to_owned());
    }
}

fn fake(setting: &Setting, lasts: Option<u32>, stops: bool, starts: bool) -> Fake {
    Fake {
        setting: setting.clone(),
        lasts,
        stops,
        starts,
        clock: Cell::new(NOW),
        ended: Cell::new(false),
        said: RefCell::new(Vec::new()),
    }
}

fn command() -> Vec<String> {
    vec!["claude".to_owned(), "--model".to_owned(), "haiku".to_owned()]
}

fn freed(setting: &Setting) -> Result<(), Box<dyn Error>> {
    let absent = stop(setting, "a", NOW + 60)
        .err()
        .ok_or("the run outlived its command")?;
    assert_eq!(absent.code, Code::Missing);
    Ok(())
}

#[test]
fn supervise_says_how_the_command_ended_and_frees_the_name() -> Result<(), Box<dyn Error>> {
    let setting = project("supervise-ends")?;
    let process = fake(&setting, Some(3), false, true);
    assert_eq!(
        supervise(&setting, "a", &command(), &process)?,
        "a ended with exit code 3\n"
    );
    assert_eq!(
        process.said.borrow().as_slice(),
        ["running a: claude --model haiku (hypha stop a ends it)\n"]
    );
    assert_eq!(process.clock.get(), NOW + 2);
    assert!(!process.ended.get());
    freed(&setting)
}

#[test]
fn supervise_ends_the_command_when_its_run_is_asked_to_stop() -> Result<(), Box<dyn Error>> {
    let setting = project("supervise-stops")?;
    let process = fake(&setting, None, true, true);
    assert_eq!(
        supervise(&setting, "a", &command(), &process)?,
        "stopped a: hypha stop ended its command\n"
    );
    assert!(process.ended.get());
    freed(&setting)
}

#[test]
fn supervise_frees_the_name_when_the_command_cannot_start() -> Result<(), Box<dyn Error>> {
    let setting = project("supervise-missing")?;
    let process = fake(&setting, None, false, false);
    let failure = supervise(&setting, "a", &command(), &process)
        .err()
        .ok_or("supervised a command that did not start")?;
    assert_eq!(failure.code, Code::Protocol);
    assert_eq!(
        failure.message,
        "the command did not start or could not be watched: no such program: check that it is installed and on PATH"
    );
    freed(&setting)
}

#[test]
fn a_snapshot_lists_the_live_runs_and_a_running_name_is_not_vacant() -> Result<(), Box<dyn Error>> {
    let setting = project("run-snapshot")?;
    begin(&setting, "a", "claude", NOW)?;
    let names: Vec<String> = snapshot(&setting.directory, NOW + 5)?
        .runs
        .into_iter()
        .map(|run| run.name)
        .collect();
    assert_eq!(names, ["a"]);
    let taken = vacant(&setting.directory, "a", NOW + 5).err().ok_or("a ran twice")?;
    assert_eq!(taken.code, Code::Exists);
    assert!(
        taken.message.starts_with("a runs already: claude, started just now"),
        "{}",
        taken.message
    );
    vacant(&setting.directory, "b", NOW + 5)?;
    assert_eq!(snapshot(&setting.directory, NOW + RUN_SECONDS)?.runs, []);
    vacant(&setting.directory, "a", NOW + RUN_SECONDS)?;
    Ok(())
}
