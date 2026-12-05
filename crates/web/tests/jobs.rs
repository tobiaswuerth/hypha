mod common;

use std::cell::RefCell;
use std::error::Error;
use std::path::PathBuf;

use common::{NOW, act, answer, door, post, project, text};
use hypha_app::{ADD, Arguments, CLI_LEASE_SECONDS, DRIVE, Order, Process, Setting, Trace, begin, work};
use hypha_web::{LOOK, respond};
use serde_json::{Value, json};

struct Done;

impl Process for Done {
    type Child = ();

    fn start(&self, _name: &str, _role: &str, _command: &[String], _trace: Trace) -> Result<(), String> {
        Ok(())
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

#[test]
fn a_look_shows_the_jobs_the_runs_and_the_drive() -> Result<(), Box<dyn Error>> {
    let folder = project("jobbed")?;
    let described = Arguments::default().with("criterion", "the tables parse");
    let added = act(
        &ADD,
        &folder,
        None,
        described.with("kind", "task").with("title", "Parse the tables"),
    )?;
    let task = added.split_whitespace().nth(1).ok_or("no id in the answer")?;
    let driven = Arguments::default().with("command", "agent {brief}").with("agents", 3);
    act(&DRIVE, &folder, None, driven)?;
    let setting = Setting {
        directory: folder.clone(),
        agent: None,
        role: None,
        lease: CLI_LEASE_SECONDS,
    };
    let order = Order {
        name: "a".to_owned(),
        task: Some(task.to_owned()),
        command: Vec::new(),
        hypha: "/bin/hypha".to_owned(),
        entropy: 5,
    };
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

    fn start(&self, _name: &str, _role: &str, _command: &[String], _trace: Trace) -> Result<(), String> {
        Ok(())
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
