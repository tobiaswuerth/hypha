mod common;

use std::error::Error;
use std::path::{Path, PathBuf};

use common::{NOW, act, answer, door, post, project, text};
use hypha_app::{ADD, Arguments, DRIVE, Setting, begin};
use hypha_web::{Door, LOOK, respond, stamped};
use serde_json::{Value, json};

const SAME_MINUTE: i64 = 10;
const NEXT_MINUTE: i64 = 60;

fn later() -> i64 {
    NOW + SAME_MINUTE
}

fn much_later() -> i64 {
    NOW + NEXT_MINUTE
}

fn looked(folder: &Path, door: &Door, seen: Option<&Value>) -> Result<Value, Box<dyn Error>> {
    let mut body = json!({ "folder": folder });
    if let (Some(seen), Some(fields)) = (seen, body.as_object_mut()) {
        fields.insert("seq".to_owned(), seen.get("seq").cloned().unwrap_or_default());
        fields.insert("stamp".to_owned(), seen.get("stamp").cloned().unwrap_or_default());
    }
    answer(&respond(&post(LOOK, &body), door))
}

fn goal(folder: &Path, title: &str) -> Result<String, Box<dyn Error>> {
    let arguments = Arguments::default()
        .with("kind", "goal")
        .with("title", title)
        .with("criterion", "the tables parse");
    act(&ADD, folder, None, arguments)
}

fn unchanged(answered: &Value, full: &Value) -> bool {
    *answered == json!({ "unchanged": true, "seq": full.get("seq") })
}

#[test]
fn a_look_at_an_unchanged_project_answers_unchanged() -> Result<(), Box<dyn Error>> {
    let folder = project("unchanged-same")?;
    goal(&folder, "Parse the tables")?;
    let door = door(&folder);
    let full = looked(&folder, &door, None)?;
    assert_eq!(full.get("nodes").and_then(Value::as_array).map(Vec::len), Some(1));
    assert!(unchanged(&looked(&folder, &door, Some(&full))?, &full));
    let in_the_minute = Door {
        clock: later,
        ..door.clone()
    };
    assert!(unchanged(&looked(&folder, &in_the_minute, Some(&full))?, &full));
    Ok(())
}

#[test]
fn a_look_that_names_no_stamp_or_another_one_answers_in_full() -> Result<(), Box<dyn Error>> {
    let folder = project("unchanged-stamp")?;
    let door = door(&folder);
    let full = looked(&folder, &door, None)?;
    let body = json!({ "folder": folder, "seq": full.get("seq") });
    assert_eq!(answer(&respond(&post(LOOK, &body), &door))?, full);
    let other = json!({ "seq": full.get("seq"), "stamp": "0" });
    assert_eq!(looked(&folder, &door, Some(&other))?, full);
    let moved = json!({ "seq": 99, "stamp": full.get("stamp") });
    assert_eq!(looked(&folder, &door, Some(&moved))?, full);
    Ok(())
}

#[test]
fn a_new_node_answers_in_full() -> Result<(), Box<dyn Error>> {
    let folder = project("unchanged-node")?;
    let door = door(&folder);
    let before = looked(&folder, &door, None)?;
    goal(&folder, "Parse the tables")?;
    let after = looked(&folder, &door, Some(&before))?;
    assert!(after.get("unchanged").is_none());
    assert_eq!(text(&after, "/nodes/0/title"), "Parse the tables");
    assert!(after.get("seq").and_then(Value::as_i64) > before.get("seq").and_then(Value::as_i64));
    Ok(())
}

#[test]
fn a_changed_setting_answers_in_full() -> Result<(), Box<dyn Error>> {
    let folder = project("unchanged-setting")?;
    let door = door(&folder);
    let before = looked(&folder, &door, None)?;
    act(&DRIVE, &folder, None, Arguments::default().with("agents", 3))?;
    let after = looked(&folder, &door, Some(&before))?;
    assert!(after.get("unchanged").is_none());
    assert_eq!(after.pointer("/drive/agents"), Some(&json!(3)));
    Ok(())
}

#[test]
fn a_run_that_begins_answers_in_full() -> Result<(), Box<dyn Error>> {
    let folder = project("unchanged-run")?;
    let door = door(&folder);
    let before = looked(&folder, &door, None)?;
    let setting = Setting {
        directory: folder.clone(),
        agent: None,
        role: None,
        lease: 60,
        run_end: None,
        home: PathBuf::new(),
    };
    begin(&setting, "a", "agent", NOW)?;
    let after = looked(&folder, &door, Some(&before))?;
    assert!(after.get("unchanged").is_none());
    assert_eq!(after.get("runs").and_then(Value::as_array).map(Vec::len), Some(1));
    Ok(())
}

#[test]
fn a_minute_later_answers_in_full() -> Result<(), Box<dyn Error>> {
    let folder = project("unchanged-minute")?;
    let door = door(&folder);
    let before = looked(&folder, &door, None)?;
    let next = Door {
        clock: much_later,
        ..door
    };
    let after = looked(&folder, &next, Some(&before))?;
    assert!(after.get("unchanged").is_none());
    assert_eq!(after.get("now"), Some(&json!(NOW + NEXT_MINUTE)));
    Ok(())
}

#[test]
fn the_stamp_ignores_lease_times_and_the_seconds_of_now_but_nothing_else() {
    let look = json!({
        "now": 100_000,
        "seq": 4,
        "nodes": [{ "id": "t-0001", "title": "Parse", "claim": { "owner": "a", "leaseUntil": 100_900, "takenAt": 5 } }],
        "planner": { "owner": "a", "until": 100_900 },
    });
    let renewed = json!({
        "now": 100_010,
        "seq": 4,
        "nodes": [{ "id": "t-0001", "title": "Parse", "claim": { "owner": "a", "leaseUntil": 101_000, "takenAt": 5 } }],
        "planner": { "owner": "a", "until": 101_000 },
    });
    assert_eq!(stamped(&look), stamped(&renewed));
    let mut retitled = renewed.clone();
    if let Some(title) = retitled.pointer_mut("/nodes/0/title") {
        *title = json!("Parse more");
    }
    assert_ne!(stamped(&look), stamped(&retitled));
    let mut taken = renewed.clone();
    if let Some(owner) = taken.pointer_mut("/nodes/0/claim/owner") {
        *owner = json!("b");
    }
    assert_ne!(stamped(&look), stamped(&taken));
    let mut minute = renewed;
    if let Some(now) = minute.pointer_mut("/now") {
        *now = json!(100_100);
    }
    assert_ne!(stamped(&look), stamped(&minute));
    assert_eq!(stamped(&json!({ "now": 1 })), stamped(&json!({ "now": 2 })));
    assert_ne!(stamped(&json!({ "now": 1 })), stamped(&json!({})));
}
