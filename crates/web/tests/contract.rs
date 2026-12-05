use std::env;
use std::error::Error;
use std::fs;
use std::path::{Path, PathBuf};

use hypha_app::{
    ADD, Arguments, CHECKPOINT, CLI_LEASE_SECONDS, CONCLUDE, Call, Census, HINT, INIT, NEXT, Setting, Spawned, Verb,
    perform,
};
use hypha_testkit::fresh;
use hypha_web::{Asked, Door, FLOW, LOOK, respond};
use serde_json::{Value, json};

const NOW: i64 = 1_767_225_600;
const FIXTURE: &str = "page/tests/fixture.json";
const FLOW_FIXTURE: &str = "tests/flowing.json";
const ACCEPT: &str = "HYPHA_ACCEPT";
const PROJECT: &str = "/home/me/shop";
const STORE: &str = "/home/me/shop/.hypha/store.db";
const STAMP: &str = "0123456789abcdef";

fn clock() -> i64 {
    NOW
}

fn entropy() -> u64 {
    11
}

fn listing() -> Vec<Spawned> {
    Vec::new()
}

fn act(verb: &Verb, folder: &Path, agent: Option<&str>, arguments: Arguments) -> Result<String, Box<dyn Error>> {
    let setting = Setting {
        directory: folder.to_path_buf(),
        agent: agent.map(str::to_owned),
        role: None,
        lease: CLI_LEASE_SECONDS,
        run_end: None,
        home: PathBuf::new(),
    };
    Ok(perform(verb, &Call::new(setting, NOW, entropy(), arguments))?)
}

fn added(
    folder: &Path,
    agent: Option<&str>,
    kind: &str,
    title: &str,
    more: Arguments,
) -> Result<String, Box<dyn Error>> {
    let added = act(&ADD, folder, agent, more.with("kind", kind).with("title", title))?;
    let id = added.split_whitespace().nth(1).ok_or("no id in the answer")?;
    Ok(id.to_owned())
}

fn goals(folder: &Path) -> Result<String, Box<dyn Error>> {
    let fast = Arguments::default().with("criterion", "a 10k-row import takes under 2 s");
    let goal = added(folder, None, "goal", "Cut the import time below 2 s", fast)?;
    let documented = Arguments::default().with("criterion", "the README explains the import");
    added(folder, None, "goal", "Document the importer", documented)?;
    Ok(goal)
}

fn scenario(name: &str) -> Result<PathBuf, Box<dyn Error>> {
    let folder = fresh!(name)?;
    act(&INIT, &folder, None, Arguments::default())?;
    let goal = goals(&folder)?;
    let under = || {
        Arguments::default()
            .with("parent", goal.as_str())
            .with("area", "import")
            .with("criterion", "the import benchmark passes")
    };
    let batch = added(&folder, None, "task", "Batch the inserts", under())?;
    let profile = added(
        &folder,
        None,
        "task",
        "Profile the importer",
        under().with("blocks", vec![batch]),
    )?;
    let bench = added(
        &folder,
        None,
        "task",
        "Write the benchmark",
        under().with("priority", 1_i64),
    )?;
    added(
        &folder,
        None,
        "task",
        "Tidy the logs",
        Arguments::default()
            .with("area", "ops")
            .with("criterion", "no log line repeats"),
    )?;
    act(
        &NEXT,
        &folder,
        Some("a"),
        Arguments::default().with("task", profile.as_str()),
    )?;
    let notes = Arguments::default()
        .with("done", "timed the parser and the inserts")
        .with("remaining", "profile the index rebuild");
    act(&CHECKPOINT, &folder, Some("a"), notes)?;
    act(
        &NEXT,
        &folder,
        Some("b"),
        Arguments::default().with("task", bench.as_str()),
    )?;
    let concluded = Arguments::default()
        .with(
            "finding",
            vec!["Row-by-row inserts take 80% of the import time".to_owned()],
        )
        .with("refs", vec!["bench/import_10k.txt".to_owned()]);
    act(&CONCLUDE, &folder, Some("b"), concluded)?;
    added(
        &folder,
        None,
        "finding",
        "The parser allocates per cell",
        Arguments::default(),
    )?;
    added(
        &folder,
        None,
        "hypothesis",
        "Batching halves the import time",
        Arguments::default(),
    )?;
    added(
        &folder,
        None,
        "decision",
        "Keep SQLite for the cache",
        Arguments::default(),
    )?;
    added(
        &folder,
        Some("a"),
        "question",
        "Which database do we target first?",
        Arguments::default().with("to", "human"),
    )?;
    act(
        &HINT,
        &folder,
        None,
        Arguments::default()
            .with("text", "Look at the parser first")
            .with("to", "a"),
    )?;
    Ok(folder)
}

fn asked(folder: &Path, path: &str) -> Result<Value, Box<dyn Error>> {
    let door = Door {
        directory: folder.to_path_buf(),
        registry: folder.join("projects"),
        port: 4000,
        token: "t".to_owned(),
        beat: 3,
        clock,
        entropy,
        census: Census::default(),
        listing,
    };
    let asked = Asked {
        host: Some("127.0.0.1:4000".to_owned()),
        token: Some("Bearer t".to_owned()),
        body: Some(json!({ "folder": folder })),
        ..Asked::new("POST", path)
    };
    Ok(serde_json::from_str(&respond(&asked, &door).body)?)
}

fn looked(folder: &Path) -> Result<Value, Box<dyn Error>> {
    let mut seen = asked(folder, LOOK)?;
    let fields = seen.as_object_mut().ok_or("the look answered no object")?;
    fields.insert("project".to_owned(), json!(PROJECT));
    fields.insert("store".to_owned(), json!(STORE));
    let stamp = fields.insert("stamp".to_owned(), json!(STAMP));
    assert_eq!(stamp.and_then(|real| real.as_str().map(str::len)), Some(STAMP.len()));
    Ok(seen)
}

fn matches(fixture: &str, seen: &Value, call: &str) -> Result<(), Box<dyn Error>> {
    let written = format!(
        "{}
",
        serde_json::to_string_pretty(seen)?
    );
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(fixture);
    if env::var_os(ACCEPT).is_some() {
        fs::write(&path, &written)?;
    }
    let kept = fs::read_to_string(&path).unwrap_or_default();
    assert!(
        kept == written,
        "{} is not what {call} at the sample project answers now: check the change, then accept it with          {ACCEPT}=1 cargo test -p hypha-web --test contract
{written}",
        path.display()
    );
    Ok(())
}

#[test]
fn the_page_fixture_is_what_a_look_at_the_sample_project_answers() -> Result<(), Box<dyn Error>> {
    let seen = looked(&scenario("fixture")?)?;
    assert_eq!(seen.get("now"), Some(&json!(NOW)));
    matches(FIXTURE, &seen, "a look")
}

#[test]
fn the_flow_fixture_is_what_the_flow_route_answers_for_the_sample_project() -> Result<(), Box<dyn Error>> {
    let seen = asked(&scenario("fixture-flow")?, FLOW)?;
    assert!(seen.get("flow").is_some());
    matches(FLOW_FIXTURE, &seen, "the flow route")
}
