mod common;

use std::error::Error;
use std::fs;

use common::{answer, door, post, project, text};
use hypha_testkit::fresh;
use hypha_web::{
    ARRANGEMENT_DEFAULT, ARRANGEMENT_KEEP, ARRANGEMENT_RESET, ARRANGEMENTS, MOST_AREAS, MOST_BESIDE, MOST_DEPTH,
    MOST_NAME_CHARS, checked, chosen, respond,
};
use serde_json::{Map, Value, json};

fn group(id: &str, panels: &[&str]) -> Value {
    json!({ "id": id, "panels": panels, "active": panels.first(), "folded": false })
}

fn sample() -> Value {
    json!({
        "version": 1,
        "root": {
            "id": "s1", "split": "row", "sizes": [0.5, 0.5],
            "children": [group("g1", &["map"]), group("g2", &["goals", "needs"])]
        }
    })
}

fn with(root: Value) -> Value {
    Value::Object(Map::from_iter([
        ("version".to_owned(), Value::from(1)),
        ("root".to_owned(), root),
    ]))
}

fn deep(levels: usize) -> Value {
    (0..levels).fold(group("g", &["map"]), |inner, level| {
        json!({ "id": format!("s{level}"), "split": "row", "sizes": [0.5, 0.5], "children": [inner, group("h", &["goals"])] })
    })
}

fn wide() -> Value {
    let row = |at: usize| {
        let groups: Vec<Value> = (0..MOST_BESIDE)
            .map(|each| group(&format!("g{at}-{each}"), &["map"]))
            .collect();
        json!({ "id": format!("s{at}"), "split": "column", "sizes": vec![1; MOST_BESIDE], "children": groups })
    };
    let rows: Vec<Value> = (0..MOST_BESIDE).map(row).collect();
    json!({ "id": "s", "split": "row", "sizes": vec![1; MOST_BESIDE], "children": rows })
}

#[test]
fn a_layout_of_splits_and_groups_is_accepted_and_written_compactly() -> Result<(), Box<dyn Error>> {
    let written = checked(&sample())?;
    assert_eq!(serde_json::from_str::<Value>(&written)?, sample());
    assert!(!written.contains('\n'));
    let lone = with(group("g1", &["map"]));
    assert!(checked(&lone).is_ok());
    Ok(())
}

#[test]
fn a_layout_that_is_no_tree_of_splits_and_groups_is_refused_with_what_is_wrong() {
    let split = |sizes: Value, count: usize| {
        let children: Vec<Value> = (0..count).map(|at| group(&format!("g{at}"), &["map"])).collect();
        with(json!({ "id": "s", "split": "row", "sizes": sizes, "children": children }))
    };
    let many = vec![0.1; MOST_BESIDE + 1];
    let cases = [
        (json!([1]), "the layout is no object"),
        (json!({ "root": {} }), "its version is not 1"),
        (json!({ "version": 2, "root": {} }), "its version is not 1"),
        (json!({ "version": 1 }), "it has no root"),
        (with(json!(3)), "an area is no object"),
        (
            with(json!({ "panels": ["map"], "active": "map", "folded": false })),
            "an area has no id",
        ),
        (
            with(json!({ "id": "G 1", "panels": ["map"], "active": "map", "folded": false })),
            "the id \"G 1\" is no plain name",
        ),
        (
            with(json!({ "id": "g", "panels": [], "active": "map", "folded": false })),
            "a group holds no panel",
        ),
        (
            with(json!({ "id": "g", "panels": [1], "active": "1", "folded": false })),
            "a panel is no name",
        ),
        (
            with(json!({ "id": "g", "panels": ["map"], "active": "goals", "folded": false })),
            "the active panel goals is not in its group",
        ),
        (
            with(json!({ "id": "g", "panels": ["map"], "active": "map" })),
            "a group does not say whether it is folded",
        ),
        (
            with(json!({ "id": "g", "panels": ["map", "map"], "active": "map", "folded": false })),
            "a group names the panel map twice",
        ),
        (split(json!([1]), 1), "a split holds fewer than two areas"),
        (split(json!([1, 1, 1]), 2), "a split has 3 sizes for 2 areas"),
        (split(json!([1, -1]), 2), "a size is no positive number"),
        (split(json!([1, "a"]), 2), "a size is no positive number"),
        (split(json!(null), 2), "a split has 0 sizes for 2 areas"),
        (
            split(Value::from(many), MOST_BESIDE + 1),
            "a split holds more than 16 areas",
        ),
        (
            with(
                json!({ "id": "s", "split": "diagonal", "sizes": [1, 1], "children": [group("a", &["map"]), group("b", &["goals"])] }),
            ),
            "a split goes \"diagonal\", not row or column",
        ),
        (with(deep(MOST_DEPTH)), "areas lie more than 16 deep"),
        (with(wide()), "it has more than 64 areas"),
        (
            with(json!({ "id": "g", "panels": ["a-panel-whose-name-is-too-long"], "active": "a", "folded": false })),
            "a panel is no plain name",
        ),
    ];
    for (layout, problem) in cases {
        assert_eq!(checked(&layout).err().as_deref(), Some(problem), "{layout}");
    }
    assert_eq!((MOST_AREAS, MOST_NAME_CHARS), (64, 16));
}

#[test]
fn the_project_layout_wins_then_the_default_and_a_broken_file_says_so() -> Result<(), Box<dyn Error>> {
    let mine = checked(&sample())?;
    let theirs = checked(&with(group("g1", &["map"])))?;
    let chose = |project: Option<&str>, default: Option<&str>| {
        let chosen = chosen(project, default);
        (chosen.layout, chosen.source, chosen.message)
    };
    assert_eq!(chose(None, None), (None, "none", String::new()));
    assert_eq!(
        chose(Some(&mine), Some(&theirs)),
        (Some(sample()), "project", String::new())
    );
    assert_eq!(chose(None, Some(&theirs)).1, "default");
    assert_eq!(chose(Some(&mine), None).1, "project");
    let (layout, source, message) = chose(Some("not json"), Some(&theirs));
    assert_eq!((layout.is_some(), source), (true, "default"));
    assert!(
        message.starts_with("the layout of this project, .hypha/layout.json, is broken (not JSON: "),
        "{message}"
    );
    assert!(
        message.ends_with("): the default layout applies until you save or reset it"),
        "{message}"
    );
    let (layout, source, message) = chose(Some("{}"), None);
    assert_eq!((layout, source), (None, "none"));
    assert!(message.contains("(its version is not 1)"), "{message}");
    let (layout, source, message) = chose(None, Some("[1]"));
    assert_eq!((layout, source), (None, "none"));
    assert!(
        message.starts_with("the default layout, layout.json in the home folder of hypha, is broken ("),
        "{message}"
    );
    assert!(
        message.ends_with("): the built-in layout applies until you save a layout as default"),
        "{message}"
    );
    let (_, _, both) = chose(Some("[1]"), Some("[2]"));
    assert!(
        both.contains("this project") && both.contains("the default layout"),
        "{both}"
    );
    Ok(())
}

#[test]
fn a_layout_is_kept_per_project_saved_as_default_and_reset_to_it() -> Result<(), Box<dyn Error>> {
    let folder = project("arrangements")?;
    let door = door(&folder);
    let asked = json!({ "folder": folder });
    let read = || answer(&respond(&post(ARRANGEMENTS, &asked), &door));
    assert_eq!(read()?, json!({ "layout": null, "source": "none", "message": "" }));
    let kept = respond(
        &post(ARRANGEMENT_KEEP, &json!({ "folder": folder, "layout": sample() })),
        &door,
    );
    assert_eq!(kept.status, 200, "{}", kept.body);
    assert_eq!(
        read()?,
        json!({ "layout": sample(), "source": "project", "message": "" })
    );
    assert!(folder.join(".hypha").join("layout.json").exists());
    let alone = with(group("g9", &["map"]));
    let saved = respond(&post(ARRANGEMENT_DEFAULT, &json!({ "layout": alone })), &door);
    assert_eq!(saved.status, 200, "{}", saved.body);
    assert_eq!(
        serde_json::from_str::<Value>(&fs::read_to_string(folder.join("layout.json"))?)?,
        alone
    );
    assert_eq!(read()?.get("source"), Some(&json!("project")));
    let reset = answer(&respond(&post(ARRANGEMENT_RESET, &asked), &door))?;
    assert_eq!(reset, json!({ "layout": alone, "source": "default", "message": "" }));
    assert!(!folder.join(".hypha").join("layout.json").exists());
    assert_eq!(read()?, reset);
    Ok(())
}

#[test]
fn a_layout_that_is_no_tree_is_refused_and_a_broken_file_falls_back_with_a_message() -> Result<(), Box<dyn Error>> {
    let folder = project("arrangements-broken")?;
    let door = door(&folder);
    let asked = json!({ "folder": folder });
    for call in [ARRANGEMENT_KEEP, ARRANGEMENT_DEFAULT] {
        let refused = respond(
            &post(call, &json!({ "folder": folder, "layout": { "version": 3 } })),
            &door,
        );
        assert_eq!(refused.status, 422);
        let body = answer(&refused)?;
        assert_eq!(text(&body, "/code"), "argument");
        assert_eq!(
            text(&body, "/error"),
            "the layout is refused: its version is not 1: reload the page and arrange it again"
        );
        let missing = respond(&post(call, &json!({ "folder": folder })), &door);
        assert_eq!(missing.status, 422);
    }
    assert!(!folder.join(".hypha").join("layout.json").exists());
    fs::write(folder.join(".hypha").join("layout.json"), "{ broken")?;
    let fallen = answer(&respond(&post(ARRANGEMENTS, &asked), &door))?;
    assert_eq!(fallen.get("layout"), Some(&Value::Null));
    assert_eq!(text(&fallen, "/source"), "none");
    assert!(
        text(&fallen, "/message").starts_with("the layout of this project"),
        "{fallen}"
    );
    let barren = respond(
        &post(ARRANGEMENTS, &json!({ "folder": fresh!("arrangements-barren")? })),
        &door,
    );
    assert_eq!(text(&answer(&barren)?, "/code"), "missing");
    Ok(())
}
