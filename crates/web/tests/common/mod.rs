use std::error::Error;
use std::path::{Path, PathBuf};

use hypha_app::{Arguments, CLI_LEASE_SECONDS, Call, Census, INIT, Setting, Spawned, Verb, perform};
use hypha_testkit::fresh;
use hypha_web::{Asked, Door, Reply};
use serde_json::Value;

pub const PORT: u16 = 4000;
pub const NOW: i64 = 100_000;
pub const REGISTRY: &str = "projects.txt";
const TOKEN: &str = "0123456789abcdef0123456789abcdef";

fn clock() -> i64 {
    NOW
}

fn entropy() -> u64 {
    7
}

pub fn listing() -> Vec<Spawned> {
    let pid = 4242;
    let spawned = |pid, parent, name: &str, seconds| Spawned {
        pid,
        parent,
        name: name.to_owned(),
        seconds,
    };
    vec![spawned(pid, 1, "agent", 7), spawned(pid + 1, pid, "build", 2)]
}

pub fn door(directory: &Path) -> Door {
    Door {
        directory: directory.to_path_buf(),
        registry: directory.join(REGISTRY),
        port: PORT,
        token: TOKEN.to_owned(),
        beat: 3,
        clock,
        entropy,
        census: Census::default(),
        listing,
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
        role: None,
        lease: CLI_LEASE_SECONDS,
        run_end: None,
        home: PathBuf::new(),
    };
    Ok(perform(verb, &Call::new(setting, NOW, 11, arguments))?)
}

pub fn project(name: &str) -> Result<PathBuf, Box<dyn Error>> {
    let folder = fresh!(name)?;
    act(&INIT, &folder, None, Arguments::default())?;
    Ok(folder)
}
