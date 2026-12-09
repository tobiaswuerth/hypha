mod common;

use std::error::Error;
use std::fs;

use common::{REGISTRY, answer, door, post, project, text};
use hypha_testkit::fresh;
use hypha_web::{DO, FORGET, HELLO, OPEN, ROLE, ROLES, TEMPLATES, TRACE, respond};
use serde_json::{Value, json};

fn done(folder: &std::path::Path, verb: &str, arguments: &Value) -> hypha_web::Reply {
    let body = json!({ "folder": folder, "verb": verb, "arguments": arguments });
    respond(&post(DO, &body), &door(folder))
}

#[test]
fn a_project_is_listed_when_opened_and_unlisted_when_forgotten() -> Result<(), Box<dyn Error>> {
    let folder = project("listed")?;
    let door = door(&folder);
    let shown = folder.display().to_string();
    let asked = json!({ "folder": folder });
    assert_eq!(
        answer(&respond(&post(HELLO, &json!({})), &door))?.get("projects"),
        Some(&json!([]))
    );
    let opened = answer(&respond(&post(OPEN, &asked), &door))?;
    assert_eq!(opened, json!({ "project": shown, "projects": [shown], "took": "" }));
    let again = answer(&respond(&post(OPEN, &asked), &door))?;
    assert_eq!(again.get("projects"), Some(&json!([shown])));
    assert_eq!(fs::read_to_string(folder.join(REGISTRY))?.trim(), shown);
    assert_eq!(
        answer(&respond(&post(HELLO, &json!({})), &door))?.get("projects"),
        Some(&json!([shown]))
    );
    let forgotten = answer(&respond(&post(FORGET, &asked), &door))?;
    assert_eq!(forgotten, json!({ "projects": [] }));
    let missing = respond(&post(OPEN, &json!({ "folder": fresh!("barren")? })), &door);
    assert_eq!(text(&answer(&missing)?, "/code"), "missing");
    Ok(())
}

#[test]
fn a_verb_runs_as_the_human_with_its_arguments() -> Result<(), Box<dyn Error>> {
    let folder = project("verbs")?;
    let arguments = json!({ "kind": "goal", "title": "Ship it", "criterion": "it ships", "area": "app" });
    let added = done(&folder, "add", &arguments);
    assert_eq!(added.status, 200, "{}", added.body);
    assert!(text(&answer(&added)?, "/text").contains("Ship it"));
    let driven = done(
        &folder,
        "drive",
        &json!({ "agents": 2, "command": "agent {brief}", "start": true }),
    );
    assert_eq!(driven.status, 200, "{}", driven.body);
    let seen = answer(&respond(
        &post("/api/look", &json!({ "folder": folder })),
        &door(&folder),
    ))?;
    assert_eq!(seen.pointer("/drive/on"), Some(&json!(true)));
    assert_eq!(seen.pointer("/drive/agents"), Some(&json!(2)));
    assert_eq!(text(&seen, "/nodes/0/criterion"), "it ships");
    assert_eq!(text(&seen, "/nodes/0/area"), "app");
    Ok(())
}

#[test]
fn the_policy_is_set_through_the_policy_verb_and_comes_back_in_the_look() -> Result<(), Box<dyn Error>> {
    let folder = project("policy")?;
    let looked = |folder: &std::path::Path| {
        answer(&respond(
            &post("/api/look", &json!({ "folder": folder })),
            &door(folder),
        ))
    };
    let before = looked(&folder)?;
    assert_eq!(
        before.pointer("/policy/0"),
        Some(&json!({
            "key": "reviews",
            "value": 2,
            "default": 2,
            "unit": "count",
            "meaning": "review runs a finding gets before it stays unverified",
            "least": 0,
            "most": 10,
        }))
    );
    assert_eq!(
        before.pointer("/policy").and_then(Value::as_array).map(Vec::len),
        Some(5)
    );
    let set = done(&folder, "policy", &json!({ "set": ["reviews=3", "tidy_at=9"] }));
    assert_eq!(set.status, 200, "{}", set.body);
    assert!(text(&answer(&set)?, "/text").contains("reviews 3 count · default 2"));
    let after = looked(&folder)?;
    assert_eq!(after.pointer("/policy/0/value"), Some(&json!(3)));
    assert_eq!(after.pointer("/policy/0/default"), Some(&json!(2)));
    let seconds = after
        .pointer("/policy")
        .and_then(Value::as_array)
        .and_then(|rows| rows.iter().find(|row| row.get("key") == Some(&json!("tidy_at"))))
        .and_then(|row| row.get("value"));
    assert_eq!(seconds, Some(&json!(9)));
    let refused = done(&folder, "policy", &json!({ "set": ["reviews=11"] }));
    assert_eq!(refused.status, 422);
    assert!(text(&answer(&refused)?, "/error").starts_with("reviews=11 is not allowed"));
    let reset = done(&folder, "policy", &json!({ "reset": ["reviews", "tidy_at"] }));
    assert_eq!(reset.status, 200, "{}", reset.body);
    assert_eq!(looked(&folder)?.pointer("/policy/0/value"), Some(&json!(2)));
    Ok(())
}

#[test]
fn a_list_of_strings_is_an_argument_and_no_arguments_is_none() -> Result<(), Box<dyn Error>> {
    let folder = project("lists")?;
    let task = done(
        &folder,
        "add",
        &json!({ "kind": "task", "title": "Parse", "criterion": "parses", "refs": ["a.md"] }),
    );
    assert_eq!(task.status, 200, "{}", task.body);
    let listed = respond(&post("/api/look", &json!({ "folder": folder })), &door(&folder));
    assert_eq!(answer(&listed)?.pointer("/nodes/0/refs"), Some(&json!(["a.md"])));
    let bare = respond(
        &post(DO, &json!({ "folder": folder, "verb": "status" })),
        &door(&folder),
    );
    assert_eq!(bare.status, 200, "{}", bare.body);
    Ok(())
}

#[test]
fn an_argument_no_parameter_takes_is_refused_with_its_name() -> Result<(), Box<dyn Error>> {
    let folder = project("odd")?;
    for odd in [json!(1.5), json!({ "a": 1 }), json!([1]), json!(null)] {
        let reply = done(&folder, "add", &json!({ "title": odd }));
        let refused = answer(&reply)?;
        assert_eq!((reply.status, text(&refused, "/code")), (422, "argument"), "{odd}");
        assert!(text(&refused, "/error").starts_with("title is "), "{refused}");
        assert!(text(&refused, "/error").contains("pass a string"), "{refused}");
    }
    Ok(())
}

#[test]
fn an_unknown_verb_is_refused() -> Result<(), Box<dyn Error>> {
    let folder = project("unknown")?;
    let reply = done(&folder, "dance", &json!({}));
    let refused = answer(&reply)?;
    assert_eq!((reply.status, text(&refused, "/code")), (422, "argument"));
    assert_eq!(
        text(&refused, "/error"),
        "\"dance\" is no command: run hypha --help for the list"
    );
    Ok(())
}

#[test]
fn a_trace_is_read_from_where_it_ended() -> Result<(), Box<dyn Error>> {
    let folder = project("traced")?;
    let door = door(&folder);
    let runs = folder.join(".hypha").join("runs");
    fs::create_dir_all(&runs)?;
    fs::write(runs.join("3.log"), "first\nsecond\n")?;
    let read = |from: u64| -> Result<Value, Box<dyn Error>> {
        answer(&respond(
            &post(TRACE, &json!({ "folder": folder, "run": 3, "from": from })),
            &door,
        ))
    };
    assert_eq!(
        read(0)?,
        json!({ "text": "first\nsecond\n", "next": 13, "more": false, "processes": [] })
    );
    assert_eq!(
        read(6)?,
        json!({ "text": "second\n", "next": 13, "more": false, "processes": [] })
    );
    let none = answer(&respond(&post(TRACE, &json!({ "folder": folder, "run": 9 })), &door))?;
    assert_eq!(none, json!({ "text": "", "next": 0, "more": false, "processes": [] }));
    Ok(())
}

#[test]
fn the_four_roles_are_listed_kept_and_reset_and_a_file_of_a_role_taken_out_is_named() -> Result<(), Box<dyn Error>> {
    let folder = project("roles")?;
    let door = door(&folder);
    let listed = answer(&respond(&post(ROLES, &json!({ "folder": folder })), &door))?;
    let roles = listed.get("roles").and_then(Value::as_array).ok_or("no roles")?;
    assert_eq!(roles.len(), 4);
    assert_eq!(listed.get("ignored"), Some(&json!([])));
    let name = text(roles.first().ok_or("no role")?, "/name").to_owned();
    assert_eq!(roles.first().and_then(|role| role.get("edited")), Some(&json!(false)));
    let edit = json!({
        "folder": folder, "name": name, "model": "small", "arguments": "--fast", "actions": "orient, next", "prompt": "Be brief."
    });
    let kept = answer(&respond(&post(ROLE, &edit), &door))?;
    assert_eq!(text(&kept, "/model"), "small");
    assert_eq!(text(&kept, "/actions"), "orient, next");
    assert_eq!(kept.get("edited"), Some(&json!(true)));
    let bad = json!({ "folder": folder, "name": name, "actions": "dance" });
    assert_eq!(respond(&post(ROLE, &bad), &door).status, 422);
    let reset = answer(&respond(
        &post(ROLE, &json!({ "folder": folder, "name": name, "reset": true })),
        &door,
    ))?;
    assert_eq!(reset.get("edited"), Some(&json!(false)));
    let roles = std::path::Path::new(&folder).join(".hypha").join("roles");
    std::fs::create_dir_all(&roles)?;
    std::fs::write(roles.join("decide.md"), "Decide.\n")?;
    let named = answer(&respond(&post(ROLES, &json!({ "folder": folder })), &door))?;
    assert_eq!(
        named.get("ignored"),
        Some(&json!([
            "the file .hypha/roles/decide.md is ignored: Hypha has no decide role any more, and the plan role does its \
             work: delete the file"
        ]))
    );
    Ok(())
}

#[test]
fn the_templates_are_listed_from_the_file_beside_the_registry() -> Result<(), Box<dyn Error>> {
    let folder = project("templates")?;
    let door = door(&folder);
    let listed = answer(&respond(&post(TEMPLATES, &json!({})), &door))?;
    let templates = listed
        .get("templates")
        .and_then(Value::as_array)
        .ok_or("no templates")?;
    assert_eq!(templates.len(), 10);
    assert!(templates.iter().all(|each| text(each, "/command").contains("{brief}")));
    fs::write(
        folder.join("templates.txt"),
        "[mine]
agent {brief}
",
    )?;
    let edited = answer(&respond(&post(TEMPLATES, &json!({})), &door))?;
    let names: Vec<&str> = edited
        .get("templates")
        .and_then(Value::as_array)
        .ok_or("no templates")?
        .iter()
        .map(|each| text(each, "/name"))
        .collect();
    assert_eq!(names.first(), Some(&"mine"));
    assert_eq!(names.len(), 11);
    fs::write(
        folder.join("templates.txt"),
        "agent {brief}
",
    )?;
    let refused = answer(&respond(&post(TEMPLATES, &json!({})), &door))?;
    assert_eq!(
        refused.get("templates").and_then(Value::as_array).map(Vec::len),
        Some(10)
    );
    assert!(text(&refused, "/problem").starts_with("templates.txt line 1:"));
    Ok(())
}
