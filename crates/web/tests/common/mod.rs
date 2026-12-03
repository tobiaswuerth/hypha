use std::error::Error;
use std::fs;
use std::path::{Path, PathBuf};

use hypha_app::{Arguments, CLI_LEASE_SECONDS, Call, INIT, Setting, Verb, perform};
use hypha_testkit::fresh;
use hypha_web::{Asked, Door, Launcher, Reply};
use serde_json::Value;

pub const PORT: u16 = 4000;
pub const NOW: i64 = 100_000;
const TOKEN: &str = "0123456789abcdef0123456789abcdef";

fn clock() -> i64 {
    NOW
}

fn entropy() -> u64 {
    7
}

fn spawned(argv: &[String], folder: &Path) -> Result<(), String> {
    if argv.first().is_some_and(|program| program == "missing") {
        return Err("program not found".to_owned());
    }
    fs::write(folder.join("launched.txt"), argv.join("\n")).map_err(|error| error.to_string())
}

pub fn launcher(terminal: &str) -> Launcher {
    Launcher {
        terminal: terminal.split_whitespace().map(str::to_owned).collect(),
        command: vec!["agent".to_owned()],
        hypha: "/bin/hypha".to_owned(),
        spawn: spawned,
    }
}

pub fn door(directory: &Path) -> Door {
    Door {
        directory: directory.to_path_buf(),
        port: PORT,
        token: TOKEN.to_owned(),
        clock,
        entropy,
        launcher: launcher("term {hypha} run {name} -- {command}"),
    }
}

pub fn post(path: &str, body: &Value) -> Asked {
    Asked {
        host: Some(format!("localhost:{PORT}")),
        token: Some(format!("Bearer {TOKEN}")),
        body: Some(body.clone()),
        ..Asked::new("POST", path)
    }
}

pub fn answer(reply: &Reply) -> Result<Value, Box<dyn Error>> {
    Ok(serde_json::from_str(&reply.body)?)
}

pub fn text<'value>(value: &'value Value, pointer: &str) -> &'value str {
    value.pointer(pointer).and_then(Value::as_str).unwrap_or_default()
}

pub fn act(verb: &Verb, folder: &Path, agent: Option<&str>, arguments: Arguments) -> Result<String, Box<dyn Error>> {
    let setting = Setting {
        directory: folder.to_path_buf(),
        agent: agent.map(str::to_owned),
        lease: CLI_LEASE_SECONDS,
    };
    Ok(perform(verb, &Call::new(setting, NOW, 11, arguments))?)
}

pub fn project(name: &str) -> Result<PathBuf, Box<dyn Error>> {
    let folder = fresh!(name)?;
    act(&INIT, &folder, None, Arguments::default())?;
    Ok(folder)
}
