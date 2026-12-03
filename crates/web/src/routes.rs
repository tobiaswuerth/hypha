use std::path::{Path, PathBuf};

use hypha_app::{Arguments, CLI_LEASE_SECONDS, Call, INIT, STOP, Setting, detail, perform, snapshot, vacant};
use hypha_domain::answers::{Code, Failure};
use hypha_domain::launch::{Placeholders, agent_command, agent_name, argv, launched};
use serde_json::{Value, json};

use crate::http::{Asked, JSON, Reply};
use crate::json::pictured;
use crate::page::{API, APP, BOARD, DRAW, ICON, INDEX, MAIN, MODEL, STYLE};

pub const LOOPBACK: &str = "127.0.0.1";
pub const HELLO: &str = "/api/hello";
pub const LOOK: &str = "/api/look";
pub const SHOW: &str = "/api/show";
pub const CREATE: &str = "/api/init";
pub const QUIT: &str = "/api/quit";
pub const LAUNCH: &str = "/api/run";
pub const STOPPING: &str = "/api/stop";
pub const CALLS: [&str; 7] = [HELLO, LOOK, SHOW, CREATE, QUIT, LAUNCH, STOPPING];
pub const HTML: &str = "text/html; charset=utf-8";
pub const SCRIPT: &str = "text/javascript; charset=utf-8";
pub const CSS: &str = "text/css; charset=utf-8";
pub const SVG: &str = "image/svg+xml";
pub const PAGES: [(&str, &str, &str); 9] = [
    ("/", HTML, INDEX),
    ("/main.js", SCRIPT, MAIN),
    ("/app.js", SCRIPT, APP),
    ("/api.js", SCRIPT, API),
    ("/draw.js", SCRIPT, DRAW),
    ("/model.js", SCRIPT, MODEL),
    ("/style.css", CSS, STYLE),
    ("/board.css", CSS, BOARD),
    ("/icon.svg", SVG, ICON),
];

#[derive(Debug, Clone)]
pub struct Launcher {
    pub terminal: Vec<String>,
    pub command: Vec<String>,
    pub hypha: String,
    pub spawn: fn(&[String], &Path) -> Result<(), String>,
}

#[derive(Debug, Clone)]
pub struct Door {
    pub directory: PathBuf,
    pub port: u16,
    pub token: String,
    pub clock: fn() -> i64,
    pub entropy: fn() -> u64,
    pub launcher: Launcher,
}

#[must_use]
pub fn respond(asked: &Asked, door: &Door) -> Reply {
    let hosts = [format!("{LOOPBACK}:{}", door.port), format!("localhost:{}", door.port)];
    if !asked.host.as_ref().is_some_and(|host| hosts.contains(host)) {
        let message = format!("address this view as http://{LOOPBACK}:{}/", door.port);
        return Reply::refused(403, "Forbidden", &message);
    }
    let path = asked.path.split('?').next().unwrap_or_default();
    match asked.method.as_str() {
        "GET" => page(path),
        "POST" => called(path, asked, door),
        _ => Reply::refused(405, "Method Not Allowed", "use GET for pages and POST for calls"),
    }
}

fn page(path: &str) -> Reply {
    let found = PAGES.iter().find(|(at, ..)| *at == path);
    found.map_or_else(
        || missing(path),
        |(_, kind, text)| Reply::new(200, "OK", kind, (*text).to_owned()),
    )
}

fn called(path: &str, asked: &Asked, door: &Door) -> Reply {
    if asked.token.as_deref() != Some(format!("Bearer {}", door.token).as_str()) {
        return Reply::refused(
            401,
            "Unauthorized",
            "open the address hypha web printed, with its #token",
        );
    }
    let Some(body) = asked.body.as_ref() else {
        return Reply::refused(400, "Bad Request", "send a JSON object, like {\"folder\": \"...\"}");
    };
    let now = (door.clock)();
    let answer = match path {
        HELLO => Ok(hello(door)),
        LOOK => folder(body)
            .and_then(|folder| snapshot(&folder, now))
            .map(|seen| pictured(&seen)),
        SHOW => shown(body, now),
        CREATE => created(body, door, now),
        LAUNCH => started(body, door, now),
        STOPPING => stopped(body, door, now),
        QUIT => {
            let message = json!({ "text": "stopped: run hypha web to start the view again" });
            return Reply {
                stop: true,
                ..Reply::json(&message)
            };
        }
        _ => return missing(path),
    };
    answer.map_or_else(|failure| failed(&failure), |value| Reply::json(&value))
}

fn hello(door: &Door) -> Value {
    json!({
        "folder": door.directory.display().to_string(),
        "version": env!("CARGO_PKG_VERSION"),
    })
}

fn shown(body: &Value, now: i64) -> Result<Value, Failure> {
    let id = body.get("id").and_then(Value::as_str).unwrap_or_default();
    let text = detail(&folder(body)?, id, now)?;
    Ok(json!({ "text": text }))
}

fn created(body: &Value, door: &Door, now: i64) -> Result<Value, Failure> {
    let setting = Setting {
        directory: folder(body)?,
        agent: None,
        lease: CLI_LEASE_SECONDS,
    };
    let call = Call::new(setting, now, (door.entropy)(), Arguments::default());
    let text = perform(&INIT, &call)?;
    Ok(json!({ "text": text }))
}

fn started(body: &Value, door: &Door, now: i64) -> Result<Value, Failure> {
    let folder = folder(body)?;
    let name = named(body);
    agent_name(name)?;
    let launcher = &door.launcher;
    agent_command(&launcher.command)?;
    vacant(&folder, name, now)?;
    let place = folder.display().to_string();
    let values = Placeholders {
        name,
        folder: &place,
        hypha: &launcher.hypha,
    };
    let words = argv(&launcher.terminal, &launcher.command, &values);
    (launcher.spawn)(&words, &folder).map_err(unopened)?;
    Ok(json!({ "text": launched(name, &launcher.command) }))
}

fn stopped(body: &Value, door: &Door, now: i64) -> Result<Value, Failure> {
    let setting = Setting {
        directory: folder(body)?,
        agent: None,
        lease: CLI_LEASE_SECONDS,
    };
    let asked = Arguments::default().with("name", named(body));
    let text = perform(&STOP, &Call::new(setting, now, (door.entropy)(), asked))?;
    Ok(json!({ "text": text }))
}

fn named(body: &Value) -> &str {
    body.get("name").and_then(Value::as_str).unwrap_or_default()
}

fn unopened(mut error: String) -> Failure {
    error.insert_str(0, "the terminal did not open: ");
    error.push_str(": set HYPHA_TERMINAL to a command that opens one, with {hypha} run {name} -- {command} in it");
    Failure::new(Code::Protocol, error)
}
fn folder(body: &Value) -> Result<PathBuf, Failure> {
    let given = body.get("folder").and_then(Value::as_str).unwrap_or_default();
    let folder = PathBuf::from(given.trim());
    if folder.is_absolute() {
        return Ok(folder);
    }
    let message = format!("{given:?} is no full path to a folder: give one like C:\\work\\shop or /home/me/shop");
    Err(Failure::new(Code::Argument, message))
}

fn failed(failure: &Failure) -> Reply {
    let body = json!({ "error": failure.message, "code": failure.code.name() });
    Reply::new(422, "Unprocessable Content", JSON, body.to_string())
}

fn missing(path: &str) -> Reply {
    Reply::refused(404, "Not Found", &format!("no page or call {path}"))
}
