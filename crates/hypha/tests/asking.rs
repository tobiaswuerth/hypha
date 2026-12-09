mod clients;
mod common;
mod hearing;

use std::error::Error;
use std::path::Path;

use clients::{call, connect_as, greet, init, leave};
use common::{hypha, said};
use hypha_testkit::fresh;
use serde_json::json;

const ASK: &str =
    "only the human sets goals: ask for one with hypha add question \"<what you need>\" --to human, or end here";
const NEW_GOAL: &str = "hypha add goal \"<what success means>\" --criterion \"<how to tell>\"";

fn answer(folder: &Path, agent: Option<&str>, arguments: &[&str]) -> Result<String, Box<dyn Error>> {
    let (done, told, complained) = said(&hypha(folder, agent).args(arguments).output()?);
    assert!(done, "{complained}");
    Ok(told)
}

fn added(folder: &Path, arguments: &[&str]) -> Result<String, Box<dyn Error>> {
    let told = answer(folder, None, &[&["add"], arguments].concat())?;
    let id = told
        .strip_prefix("added ")
        .and_then(|rest| rest.split_whitespace().next())
        .ok_or("add named no id")?;
    Ok(id.to_owned())
}

fn planned(folder: &Path, agent: Option<&str>) -> Result<String, Box<dyn Error>> {
    answer(folder, agent, &["next", "--claim"])
}

#[test]
fn an_agent_is_told_that_only_the_human_sets_goals_and_the_human_how_to_set_one() -> Result<(), Box<dyn Error>> {
    let folder = fresh!("asking-cli")?;
    assert!(init(&folder)?);
    let oriented = answer(&folder, Some("a"), &["orient"])?;
    assert!(oriented.contains(&format!("none open: {ASK}\n")), "{oriented}");
    assert!(!oriented.contains("hypha add goal"), "{oriented}");
    let mine = answer(&folder, None, &["orient"])?;
    assert!(mine.contains(&format!("none open: {NEW_GOAL}\n")), "{mine}");
    let asked = planned(&folder, Some("a"))?;
    assert!(
        asked.starts_with(&format!("nothing ready, and no goal yet: {ASK}\n")),
        "{asked}"
    );
    let told = planned(&folder, Some("human"))?;
    assert!(
        told.starts_with(&format!("nothing ready, and no goal yet: {NEW_GOAL}\n")),
        "{told}"
    );
    let goal = added(
        &folder,
        &[
            "goal",
            "Cut the import time",
            "--criterion",
            "an import takes under 2 s",
        ],
    )?;
    answer(&folder, None, &["update", &goal, "--status", "met"])?;
    let over = planned(&folder, Some("a"))?;
    assert!(
        over.starts_with(&format!("nothing ready: every goal is met or dropped; {ASK}\n")),
        "{over}"
    );
    let next = planned(&folder, Some("human"))?;
    let expected = format!("nothing ready: every goal is met or dropped; {NEW_GOAL} sets the next\n");
    assert!(next.starts_with(&expected), "{next}");
    let parked = added(
        &folder,
        &["goal", "Ship the docs", "--criterion", "the docs are online"],
    )?;
    answer(&folder, None, &["update", &parked, "--status", "later"])?;
    let later = planned(&folder, Some("a"))?;
    let take_up = "nothing ready: no goal is open; take a later one up with hypha update <id> --status open, or ";
    assert!(later.starts_with(&format!("{take_up}{ASK}\n")), "{later}");
    let yours = planned(&folder, Some("human"))?;
    assert!(
        yours.starts_with(&format!("{take_up}{NEW_GOAL} sets the next\n")),
        "{yours}"
    );
    Ok(())
}

#[test]
fn an_agent_over_mcp_is_told_that_only_the_human_sets_goals() -> Result<(), Box<dyn Error>> {
    let folder = fresh!("asking-mcp")?;
    assert!(init(&folder)?);
    let mut client = connect_as(&folder, Some("a"), None)?;
    greet(&mut client)?;
    for (tool, arguments) in [("orient", json!({})), ("next", json!({"claim": true}))] {
        let (failed, told) = call(&mut client, tool, &arguments)?;
        assert!(!failed, "{told}");
        assert!(told.contains(ASK), "{tool}: {told}");
        assert!(!told.contains("hypha add goal"), "{tool}: {told}");
    }
    assert_eq!(leave(client)?, (true, String::new()));
    Ok(())
}
