use std::error::Error;
use std::fs;
use std::path::{Path, PathBuf};

use hypha_app::{ADD, Arguments, CHECKPOINT, CLI_LEASE_SECONDS, Call, INIT, NEXT, Setting, Verb, begin, perform};
use hypha_testkit::fresh;
use hypha_web::{
    Asked, CALLS, CREATE, Door, HELLO, LAUNCH, LOOK, Launcher, PAGES, QUIT, Reply, SHOW, STOPPING, respond,
};
use serde_json::{Value, json};

const PORT: u16 = 4000;
const TOKEN: &str = "0123456789abcdef0123456789abcdef";
const NOW: i64 = 100_000;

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

fn launcher(terminal: &str) -> Launcher {
    Launcher {
        terminal: terminal.split_whitespace().map(str::to_owned).collect(),
        command: vec!["claude".to_owned()],
        hypha: "/bin/hypha".to_owned(),
        spawn: spawned,
    }
}

fn door(directory: &Path) -> Door {
    Door {
        directory: directory.to_path_buf(),
        port: PORT,
        token: TOKEN.to_owned(),
        clock,
        entropy,
        launcher: launcher("term {hypha} run {name} -- {command}"),
    }
}

fn get(path: &str) -> Asked {
    Asked {
        host: Some(format!("127.0.0.1:{PORT}")),
        ..Asked::new("GET", path)
    }
}

fn post(path: &str, body: &Value) -> Asked {
    Asked {
        host: Some(format!("localhost:{PORT}")),
        token: Some(format!("Bearer {TOKEN}")),
        body: Some(body.clone()),
        ..Asked::new("POST", path)
    }
}

fn answer(reply: &Reply) -> Result<Value, Box<dyn Error>> {
    Ok(serde_json::from_str(&reply.body)?)
}

fn text<'value>(value: &'value Value, pointer: &str) -> &'value str {
    value.pointer(pointer).and_then(Value::as_str).unwrap_or_default()
}

fn act(verb: &Verb, folder: &Path, agent: Option<&str>, arguments: Arguments) -> Result<String, Box<dyn Error>> {
    let setting = Setting {
        directory: folder.to_path_buf(),
        agent: agent.map(str::to_owned),
        lease: CLI_LEASE_SECONDS,
    };
    Ok(perform(verb, &Call::new(setting, NOW, 11, arguments))?)
}

fn added(folder: &Path, kind: &str, title: &str, more: Arguments) -> Result<String, Box<dyn Error>> {
    let added = act(&ADD, folder, None, more.with("kind", kind).with("title", title))?;
    let id = added.split_whitespace().nth(1).ok_or("no id in the answer")?;
    Ok(id.to_owned())
}

fn project(name: &str) -> Result<PathBuf, Box<dyn Error>> {
    let folder = fresh!(name)?;
    act(&INIT, &folder, None, Arguments::default())?;
    Ok(folder)
}

#[test]
fn the_pages_are_served_with_their_kinds() -> Result<(), Box<dyn Error>> {
    let door = door(&fresh!("pages")?);
    for (path, kind, text) in PAGES {
        let reply = respond(&get(path), &door);
        assert_eq!((reply.status, reply.kind, reply.body.as_str()), (200, kind, text));
    }
    assert_eq!(respond(&get("/?from=bookmark"), &door).status, 200);
    let missing = respond(&get("/admin"), &door);
    assert_eq!(
        (missing.status, answer(&missing)?),
        (404, json!({ "error": "no page or call /admin" }))
    );
    Ok(())
}

#[test]
fn a_request_to_another_host_or_with_another_method_is_refused() -> Result<(), Box<dyn Error>> {
    let door = door(&fresh!("hosts")?);
    for host in [None, Some("evil.example:4000"), Some("127.0.0.1:4001")] {
        let asked = Asked {
            host: host.map(str::to_owned),
            ..get("/")
        };
        let reply = respond(&asked, &door);
        assert_eq!(reply.status, 403, "{host:?}");
        assert_eq!(
            text(&answer(&reply)?, "/error"),
            "address this view as http://127.0.0.1:4000/"
        );
    }
    let deleted = Asked {
        method: "DELETE".to_owned(),
        ..get("/")
    };
    assert_eq!(respond(&deleted, &door).status, 405);
    Ok(())
}

#[test]
fn a_call_needs_the_token_and_a_json_body() -> Result<(), Box<dyn Error>> {
    let folder = fresh!("guarded")?;
    let door = door(&folder);
    let without = Asked {
        token: None,
        ..post(HELLO, &json!({}))
    };
    let wrong = Asked {
        token: Some("Bearer guessed".to_owned()),
        ..post(HELLO, &json!({}))
    };
    for asked in [without, wrong] {
        let reply = respond(&asked, &door);
        assert_eq!(reply.status, 401);
        assert_eq!(
            text(&answer(&reply)?, "/error"),
            "open the address hypha web printed, with its #token"
        );
    }
    let bodiless = Asked {
        body: None,
        ..post(HELLO, &json!({}))
    };
    assert_eq!(respond(&bodiless, &door).status, 400);
    assert_eq!(respond(&post("/api/drop", &json!({})), &door).status, 404);
    let hello = respond(&post(HELLO, &json!({})), &door);
    let greeted = answer(&hello)?;
    assert_eq!(text(&greeted, "/folder"), folder.display().to_string());
    assert_eq!(text(&greeted, "/version"), env!("CARGO_PKG_VERSION"));
    Ok(())
}

#[test]
fn a_project_is_created_and_loaded_by_its_folder() -> Result<(), Box<dyn Error>> {
    let folder = fresh!("planted")?;
    let door = door(&folder);
    let asked = json!({ "folder": folder.display().to_string() });
    let created = respond(&post(CREATE, &asked), &door);
    assert_eq!(created.status, 200);
    assert!(text(&answer(&created)?, "/text").starts_with("created the project in "));
    let again = respond(&post(CREATE, &asked), &door);
    assert_eq!((again.status, text(&answer(&again)?, "/code")), (422, "exists"));
    let below = folder.join("src");
    std::fs::create_dir_all(&below)?;
    let looked = respond(&post(LOOK, &json!({ "folder": below })), &door);
    let seen = answer(&looked)?;
    assert_eq!(text(&seen, "/project"), folder.display().to_string());
    assert_eq!(seen.get("nodes"), Some(&json!([])));
    Ok(())
}

#[test]
fn a_folder_that_is_relative_or_holds_no_project_is_refused_with_the_fix() -> Result<(), Box<dyn Error>> {
    let empty = fresh!("barren")?;
    let door = door(&empty);
    let relative = respond(&post(LOOK, &json!({ "folder": "shop" })), &door);
    let refused = answer(&relative)?;
    assert_eq!((relative.status, text(&refused, "/code")), (422, "argument"));
    assert!(text(&refused, "/error").starts_with("\"shop\" is no full path to a folder: give one like "));
    let unfolded = respond(&post(LOOK, &json!({})), &door);
    assert!(text(&answer(&unfolded)?, "/error").starts_with("\"\" is no full path to a folder"));
    let missing = respond(&post(LOOK, &json!({ "folder": empty })), &door);
    assert_eq!(text(&answer(&missing)?, "/code"), "missing");
    Ok(())
}

#[test]
fn a_look_shows_the_whole_project_as_json() -> Result<(), Box<dyn Error>> {
    let folder = project("overview")?;
    let shipped = Arguments::default().with("criterion", "the importer ships");
    let goal = added(&folder, "goal", "Ship the importer", shipped)?;
    let under = || {
        Arguments::default()
            .with("parent", goal.as_str())
            .with("criterion", "it is done")
    };
    let last = added(&folder, "task", "Load the warehouse", under())?;
    let first = added(
        &folder,
        "task",
        "Parse the tables",
        under().with("blocks", vec![last.clone()]),
    )?;
    act(
        &NEXT,
        &folder,
        Some("a"),
        Arguments::default().with("task", first.as_str()),
    )?;
    act(
        &CHECKPOINT,
        &folder,
        Some("a"),
        Arguments::default().with("done", "read the sheets"),
    )?;
    let finding = added(&folder, "finding", "Inserts are slow", Arguments::default())?;
    act(&NEXT, &folder, Some("p"), Arguments::default().with("claim", true))?;

    let seen = answer(&respond(&post(LOOK, &json!({ "folder": folder })), &door(&folder)))?;
    assert_eq!(seen.get("now"), Some(&json!(NOW)));
    let nodes = seen.get("nodes").and_then(Value::as_array).ok_or("no nodes")?;
    let parsing = nodes
        .iter()
        .find(|node| node.get("id") == Some(&json!(first)))
        .ok_or("no task to parse")?;
    assert_eq!(text(parsing, "/kind"), "task");
    assert_eq!(text(parsing, "/status"), "claimed");
    assert_eq!(text(parsing, "/claim/owner"), "a");
    let links = seen.get("links").and_then(Value::as_array).ok_or("no links")?;
    assert!(links.contains(&json!({ "source": first, "relation": "blocks", "target": last, "label": "" })));
    let agents: Vec<&str> = seen
        .get("agents")
        .and_then(Value::as_array)
        .ok_or("no agents")?
        .iter()
        .map(|agent| text(agent, "/name"))
        .collect();
    assert!(agents.contains(&"a") && agents.contains(&"p"), "{agents:?}");
    assert_eq!(text(&seen, "/checkpoints/0/done"), "read the sheets");
    assert_eq!(text(&seen, "/checkpoints/0/task"), first);
    assert_eq!(
        seen.get("blocked"),
        Some(&json!([{ "task": last, "blockers": [first] }]))
    );
    assert_eq!(text(&seen, "/concerns/0/trouble"), "EVIDENCE");
    assert!(text(&seen, "/concerns/0/subject").starts_with(&finding));
    assert_eq!(text(&seen, "/planner/owner"), "p");
    assert_eq!(text(&seen, "/changes/0/actor"), "human");
    assert_eq!(text(&seen, "/changes/0/operation"), "add");
    assert_eq!(seen.get("ready"), Some(&json!([])));
    Ok(())
}

#[test]
fn a_node_is_shown_by_its_id() -> Result<(), Box<dyn Error>> {
    let folder = project("shown")?;
    let door = door(&folder);
    let parsed = Arguments::default().with("criterion", "the tables parse");
    let task = added(&folder, "task", "Parse the tables", parsed)?;
    let shown = respond(&post(SHOW, &json!({ "folder": folder, "id": task })), &door);
    assert!(text(&answer(&shown)?, "/text").starts_with(&task));
    let unknown = respond(&post(SHOW, &json!({ "folder": folder, "id": "t-zzzz" })), &door);
    assert_eq!(
        text(&answer(&unknown)?, "/error"),
        "no node t-zzzz: find its id with hypha find"
    );
    Ok(())
}

#[test]
fn quit_answers_and_stops_the_view() -> Result<(), Box<dyn Error>> {
    let reply = respond(&post(QUIT, &json!({})), &door(&fresh!("quit")?));
    assert_eq!(reply.status, 200);
    assert!(reply.stop);
    assert_eq!(
        text(&answer(&reply)?, "/text"),
        "stopped: run hypha web to start the view again"
    );
    assert_eq!(CALLS, [HELLO, LOOK, SHOW, CREATE, QUIT, LAUNCH, STOPPING]);
    Ok(())
}

#[test]
fn launch_opens_a_terminal_that_runs_the_agent_in_the_project() -> Result<(), Box<dyn Error>> {
    let folder = project("launched")?;
    let door = door(&folder);
    let reply = respond(&post(LAUNCH, &json!({ "folder": folder, "name": "a" })), &door);
    assert_eq!(reply.status, 200, "{}", reply.body);
    assert_eq!(
        text(&answer(&reply)?, "/text"),
        "started a in a new terminal: it runs claude until hypha stop a ends it"
    );
    assert_eq!(
        fs::read_to_string(folder.join("launched.txt"))?,
        "term\n/bin/hypha\nrun\na\n--\nclaude"
    );
    Ok(())
}

#[test]
fn launch_refuses_a_name_that_cannot_name_an_agent_or_runs_already() -> Result<(), Box<dyn Error>> {
    let folder = project("launch-refused")?;
    let door = door(&folder);
    let unnamed = respond(&post(LAUNCH, &json!({ "folder": folder, "name": "a b" })), &door);
    assert_eq!(
        (unnamed.status, text(&answer(&unnamed)?, "/code").to_owned()),
        (422, "argument".to_owned())
    );
    let setting = Setting {
        directory: folder.clone(),
        agent: None,
        lease: CLI_LEASE_SECONDS,
    };
    begin(&setting, "a", "claude", NOW)?;
    let twice = respond(&post(LAUNCH, &json!({ "folder": folder, "name": "a" })), &door);
    assert_eq!(
        (twice.status, text(&answer(&twice)?, "/code").to_owned()),
        (422, "exists".to_owned())
    );
    assert!(!folder.join("launched.txt").exists());
    Ok(())
}

#[test]
fn launch_says_how_to_choose_a_terminal_when_none_opens() -> Result<(), Box<dyn Error>> {
    let folder = project("launch-missing")?;
    let door = Door {
        launcher: launcher("missing {hypha} run {name} -- {command}"),
        ..door(&folder)
    };
    let reply = respond(&post(LAUNCH, &json!({ "folder": folder, "name": "a" })), &door);
    let refused = answer(&reply)?;
    assert_eq!((reply.status, text(&refused, "/code")), (422, "protocol"));
    assert_eq!(
        text(&refused, "/error"),
        "the terminal did not open: program not found: set HYPHA_TERMINAL to a command that opens one, with {hypha} \
         run {name} -- {command} in it"
    );
    Ok(())
}

#[test]
fn stopping_asks_a_run_to_end_and_says_when_there_is_none() -> Result<(), Box<dyn Error>> {
    let folder = project("stopping")?;
    let door = door(&folder);
    let setting = Setting {
        directory: folder.clone(),
        agent: None,
        lease: CLI_LEASE_SECONDS,
    };
    begin(&setting, "a", "claude", NOW)?;
    let asked = respond(&post(STOPPING, &json!({ "folder": folder, "name": "a" })), &door);
    assert_eq!(asked.status, 200, "{}", asked.body);
    assert!(text(&answer(&asked)?, "/text").starts_with("asked a's run to stop"));
    let none = respond(&post(STOPPING, &json!({ "folder": folder, "name": "b" })), &door);
    assert_eq!(
        (none.status, text(&answer(&none)?, "/code").to_owned()),
        (422, "missing".to_owned())
    );
    Ok(())
}

#[test]
fn a_look_lists_the_agents_that_run() -> Result<(), Box<dyn Error>> {
    let folder = project("running")?;
    let setting = Setting {
        directory: folder.clone(),
        agent: None,
        lease: CLI_LEASE_SECONDS,
    };
    begin(&setting, "a", "claude --model haiku", NOW)?;
    let reply = respond(&post(LOOK, &json!({ "folder": folder })), &door(&folder));
    let seen = answer(&reply)?;
    assert_eq!(
        seen.get("runs"),
        Some(&json!([{ "name": "a", "command": "claude --model haiku", "startedAt": NOW, "stop": false }]))
    );
    Ok(())
}
