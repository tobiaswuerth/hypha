mod common;

use std::cell::RefCell;
use std::error::Error;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};

use common::{NOW, act, answer, door, listing, post, project, text};
use hypha_app::{ADD, Arguments, CLI_LEASE_SECONDS, DRIVE, Order, Process, Setting, Spawned, Trace, begin, work};
use hypha_web::{Door, LOOK, TRACE, respond};
use serde_json::{Value, json};

struct Done;

impl Process for Done {
    type Child = ();

    fn start(&self, _name: &str, _role: &str, _ends: i64, _command: &[String], _trace: Trace) -> Result<(), String> {
        Ok(())
    }

    fn id(&self, _child: &()) -> u32 {
        0
    }

    fn poll(&self, _child: &mut ()) -> Result<Option<Option<i32>>, String> {
        Ok(Some(Some(0)))
    }

    fn end(&self, _child: &mut ()) -> Result<(), String> {
        Ok(())
    }

    fn pause(&self) {}

    fn now(&self) -> i64 {
        NOW
    }

    fn say(&self, _text: &str) {}
}

static LISTED: AtomicUsize = AtomicUsize::new(0);

fn counted() -> Vec<Spawned> {
    LISTED.fetch_add(1, Ordering::SeqCst);
    listing()
}

struct Probe<'folder> {
    folder: &'folder Path,
    door: Door,
    seen: RefCell<Vec<Value>>,
}

impl Process for Probe<'_> {
    type Child = ();

    fn start(&self, _name: &str, _role: &str, _ends: i64, _command: &[String], _trace: Trace) -> Result<(), String> {
        Ok(())
    }

    fn id(&self, _child: &()) -> u32 {
        4242
    }

    fn poll(&self, _child: &mut ()) -> Result<Option<Option<i32>>, String> {
        let asked = post(TRACE, &json!({ "folder": self.folder, "run": 1 }));
        let mut seen = Value::Null;
        for _ in 0..5 {
            seen = answer(&respond(&asked, &self.door)).map_err(|error| error.to_string())?;
        }
        let first = self.seen.borrow().is_empty();
        self.seen.borrow_mut().push(seen);
        Ok((!first).then_some(Some(0)))
    }

    fn end(&self, _child: &mut ()) -> Result<(), String> {
        Ok(())
    }

    fn pause(&self) {}

    fn now(&self) -> i64 {
        NOW
    }

    fn say(&self, _text: &str) {}
}

fn driven(name: &str) -> Result<(PathBuf, String, Setting, Order), Box<dyn Error>> {
    let folder = project(name)?;
    let described = Arguments::default().with("criterion", "the tables parse");
    let added = act(
        &ADD,
        &folder,
        None,
        described.with("kind", "task").with("title", "Parse the tables"),
    )?;
    let task = added.split_whitespace().nth(1).ok_or("no id in the answer")?.to_owned();
    let command = Arguments::default().with("command", "agent {brief}").with("agents", 3);
    act(&DRIVE, &folder, None, command)?;
    let setting = Setting {
        directory: folder.clone(),
        agent: None,
        role: None,
        lease: CLI_LEASE_SECONDS,
        run_end: None,
        home: PathBuf::new(),
    };
    let order = Order {
        name: "a".to_owned(),
        task: Some(task.clone()),
        command: Vec::new(),
        hypha: "/bin/hypha".to_owned(),
        entropy: 5,
    };
    Ok((folder, task, setting, order))
}

#[test]
fn a_look_shows_the_jobs_the_runs_and_the_drive() -> Result<(), Box<dyn Error>> {
    let (folder, task, setting, order) = driven("jobbed")?;
    work(&setting, &order, &Done)?;
    begin(&setting, "b", "agent", NOW)?;

    let seen = answer(&respond(&post(LOOK, &json!({ "folder": folder })), &door(&folder)))?;
    let jobs = seen.get("jobs").and_then(Value::as_array).ok_or("no jobs")?;
    let job = jobs.first().ok_or("no job")?;
    assert_eq!(job.get("name"), Some(&json!("a")));
    assert_eq!(job.get("node"), Some(&json!(task)));
    assert_eq!(job.get("startedAt"), Some(&json!(NOW)));
    assert!(job.get("endedAt").is_some_and(|ended| !ended.is_null()), "{job}");
    let runs = seen.get("runs").and_then(Value::as_array).ok_or("no runs")?;
    let live = runs.first().ok_or("no run")?;
    assert_eq!(text(live, "/name"), "b");
    assert_eq!(live.get("command"), Some(&json!("agent")));
    assert_eq!(live.get("minutes"), Some(&json!(0)));
    assert_eq!(seen.pointer("/drive/agents"), Some(&json!(3)));
    assert_eq!(seen.pointer("/drive/command"), Some(&json!("agent {brief}")));
    Ok(())
}

struct Looking {
    folder: PathBuf,
    seen: RefCell<Option<Result<Value, Box<dyn Error>>>>,
}

impl Process for Looking {
    type Child = ();

    fn start(&self, _name: &str, _role: &str, _ends: i64, _command: &[String], _trace: Trace) -> Result<(), String> {
        Ok(())
    }

    fn id(&self, _child: &()) -> u32 {
        0
    }

    fn poll(&self, _child: &mut ()) -> Result<Option<Option<i32>>, String> {
        let reply = respond(&post(LOOK, &json!({ "folder": self.folder })), &door(&self.folder));
        self.seen.replace(Some(answer(&reply)));
        Ok(Some(Some(0)))
    }

    fn end(&self, _child: &mut ()) -> Result<(), String> {
        Ok(())
    }

    fn pause(&self) {}

    fn now(&self) -> i64 {
        NOW
    }

    fn say(&self, _text: &str) {}
}

#[test]
fn a_look_while_an_agent_works_gives_its_run_the_minutes_of_its_role() -> Result<(), Box<dyn Error>> {
    let folder = project("leashed")?;
    let described = Arguments::default().with("criterion", "the tables parse");
    let added = act(
        &ADD,
        &folder,
        None,
        described.with("kind", "task").with("title", "Parse the tables"),
    )?;
    let task = added.split_whitespace().nth(1).ok_or("no id in the answer")?;
    act(
        &DRIVE,
        &folder,
        None,
        Arguments::default().with("command", "agent {brief}"),
    )?;
    let setting = Setting {
        directory: folder.clone(),
        agent: None,
        role: None,
        lease: CLI_LEASE_SECONDS,
        run_end: None,
        home: PathBuf::new(),
    };
    let order = Order {
        name: "a".to_owned(),
        task: Some(task.to_owned()),
        command: Vec::new(),
        hypha: "/bin/hypha".to_owned(),
        entropy: 5,
    };
    let looking = Looking {
        folder,
        seen: RefCell::new(None),
    };
    work(&setting, &order, &looking)?;
    let seen = looking.seen.take().ok_or("the command was never polled")??;
    let runs = seen.get("runs").and_then(Value::as_array).ok_or("no runs")?;
    let [live] = runs.as_slice() else {
        return Err(format!("not one run: {runs:?}").into());
    };
    assert_eq!(text(live, "/name"), "a");
    assert_eq!(live.get("minutes"), Some(&json!(5)));
    assert_eq!(seen.pointer("/jobs/0/startedAt"), Some(&json!(NOW)));
    Ok(())
}

#[test]
fn a_trace_lists_the_processes_of_a_live_run_and_none_once_it_ended() -> Result<(), Box<dyn Error>> {
    let (folder, _, setting, order) = driven("traced-live")?;
    let probe = Probe {
        folder: &folder,
        door: Door {
            listing: counted,
            ..door(&folder)
        },
        seen: RefCell::new(Vec::new()),
    };
    work(&setting, &order, &probe)?;
    let live = json!([
        { "pid": 4242, "parent": 1, "name": "agent", "seconds": 7 },
        { "pid": 4243, "parent": 4242, "name": "build", "seconds": 2 }
    ]);
    let seen = probe.seen.borrow();
    assert_eq!(seen.len(), 2);
    assert_eq!(LISTED.load(Ordering::SeqCst), 1);
    for during in seen.iter() {
        assert_eq!(during.get("processes"), Some(&live));
    }
    let after = answer(&respond(
        &post(TRACE, &json!({ "folder": folder, "run": 1 })),
        &door(&folder),
    ))?;
    assert_eq!(after.get("processes"), Some(&json!([])));
    Ok(())
}
