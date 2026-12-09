mod common;

use std::error::Error;
use std::path::Path;

use common::{NOW, PORT, act, answer, door, post, project, text};
use hypha_app::{ADD, Arguments, CHECKPOINT, NEXT, snapshot};
use hypha_domain::states::TaskState;
use hypha_testkit::fresh;
use hypha_web::{
    ARRANGEMENT_DEFAULT, ARRANGEMENT_KEEP, ARRANGEMENT_RESET, ARRANGEMENTS, Asked, CALLS, DO, DRIVE_DEFAULT, FLOW,
    FORGET, HELLO, LOOK, OPEN, PAGES, QUIT, ROLE, ROLES, SHOW, TEMPLATES, TRACE, pictured, respond,
};
use serde_json::{Value, json};

fn get(path: &str) -> Asked {
    Asked {
        host: Some(format!("127.0.0.1:{PORT}")),
        ..Asked::new("GET", path)
    }
}

fn added(folder: &Path, kind: &str, title: &str, more: Arguments) -> Result<String, Box<dyn Error>> {
    let added = act(&ADD, folder, None, more.with("kind", kind).with("title", title))?;
    let id = added.split_whitespace().nth(1).ok_or("no id in the answer")?;
    Ok(id.to_owned())
}

#[test]
fn a_look_gives_each_task_its_state_with_the_ids_the_runner_and_the_count_it_names() -> Result<(), Box<dyn Error>> {
    let folder = project("states")?;
    let mut seen = snapshot(&folder, NOW)?;
    seen.states = [
        ("t-0001", TaskState::Ready),
        ("t-0002", TaskState::Running("a1".to_owned())),
        (
            "t-0003",
            TaskState::Waits(vec!["g-0001".to_owned(), "t-0001".to_owned()]),
        ),
        ("t-0004", TaskState::Planning),
        ("t-0005", TaskState::Stuck(2)),
        ("t-0006", TaskState::Moot),
        ("t-0007", TaskState::Later),
        ("t-0008", TaskState::Review(2)),
        ("t-0009", TaskState::Done),
        ("t-0010", TaskState::Dropped),
    ]
    .into_iter()
    .map(|(id, state)| (id.to_owned(), state))
    .collect();
    let shown =
        |name: &str, ids: &[&str], by: &str, count: u32| json!({ "name": name, "ids": ids, "by": by, "count": count });
    assert_eq!(
        pictured(&seen).get("states"),
        Some(&json!({
            "t-0001": shown("ready", &[], "", 0),
            "t-0002": shown("running", &[], "a1", 0),
            "t-0003": shown("waits", &["g-0001", "t-0001"], "", 0),
            "t-0004": shown("planning", &[], "", 0),
            "t-0005": shown("stuck", &[], "", 2),
            "t-0006": shown("moot", &[], "", 0),
            "t-0007": shown("later", &[], "", 0),
            "t-0008": shown("review", &[], "", 2),
            "t-0009": shown("done", &[], "", 0),
            "t-0010": shown("dropped", &[], "", 0),
        }))
    );
    Ok(())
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
            "open the address hypha serve printed, with its #token"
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
fn a_look_from_below_the_project_finds_it() -> Result<(), Box<dyn Error>> {
    let folder = project("below")?;
    let below = folder.join("src");
    std::fs::create_dir_all(&below)?;
    let looked = respond(&post(LOOK, &json!({ "folder": below })), &door(&folder));
    let seen = answer(&looked)?;
    assert_eq!(text(&seen, "/project"), folder.display().to_string());
    assert_eq!(seen.get("nodes"), Some(&json!([])));
    assert_eq!(seen.get("jobs"), Some(&json!([])));
    assert_eq!(seen.pointer("/drive/on"), Some(&json!(false)));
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
        "stopped: run hypha serve to start the view again"
    );
    assert_eq!(
        CALLS,
        [
            HELLO,
            LOOK,
            SHOW,
            OPEN,
            FORGET,
            DO,
            TRACE,
            ROLES,
            ROLE,
            TEMPLATES,
            ARRANGEMENTS,
            ARRANGEMENT_KEEP,
            ARRANGEMENT_DEFAULT,
            ARRANGEMENT_RESET,
            FLOW,
            QUIT,
            DRIVE_DEFAULT
        ]
    );
    Ok(())
}
