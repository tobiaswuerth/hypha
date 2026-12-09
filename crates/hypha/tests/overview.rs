mod common;

use std::error::Error;
use std::path::Path;

use common::{hypha, said};
use hypha_testkit::fresh;

fn told(folder: &Path, agent: Option<&str>, arguments: &[&str]) -> Result<(bool, String, String), Box<dyn Error>> {
    Ok(said(&hypha(folder, agent).args(arguments).output()?))
}

#[test]
fn an_agent_s_summary_of_the_project_cites_a_node_on_each_line_and_the_policy_says_how_often_it_comes()
-> Result<(), Box<dyn Error>> {
    let folder = fresh!("overview-cli")?;
    assert!(told(&folder, None, &["init"])?.0);
    let (_, made, _) = told(
        &folder,
        None,
        &["add", "goal", "Cut the import time", "--criterion", "under 2 s"],
    )?;
    let goal = made
        .strip_prefix("added ")
        .and_then(|rest| rest.split_whitespace().next())
        .ok_or("add named no id")?;
    let bare = [
        "add",
        "summary",
        "Where the import stands",
        "--body",
        "the import is slow",
    ];
    let (done, _, complained) = told(&folder, Some("a"), &bare)?;
    assert!(!done);
    assert!(
        complained.starts_with("error: line 1 of the summary of the project names no node: "),
        "{complained}"
    );
    let body = format!("{goal} open: nothing found yet ({goal})");
    let cited = ["add", "summary", "Where the import stands", "--body", &body];
    let (done, added, complained) = told(&folder, Some("a"), &cited)?;
    assert!(done, "{complained}");
    assert!(added.starts_with("added s-"), "{added}");
    let (done, own, complained) = told(&folder, None, &bare)?;
    assert!(done, "{complained}");
    assert!(own.starts_with("added s-"), "{own}");
    let (set, _, complained) = told(&folder, None, &["policy", "--set", "overview=50"])?;
    assert!(set, "{complained}");
    let (_, listed, _) = told(&folder, None, &["policy"])?;
    assert!(
        listed.contains("overview 50 count · default 0 · 0 to 1000 · "),
        "{listed}"
    );
    let (wrong, _, complained) = told(&folder, None, &["policy", "--set", "overview=1001"])?;
    assert!(!wrong);
    assert!(complained.contains("overview=1001 is not allowed"), "{complained}");
    Ok(())
}

fn added(said: &str) -> Result<String, Box<dyn Error>> {
    Ok(said
        .strip_prefix("added ")
        .and_then(|rest| rest.split_whitespace().next())
        .ok_or("add named no id")?
        .to_owned())
}

#[test]
fn an_agent_keeps_the_summary_of_the_project_unless_another_with_its_sources_supersedes_it_and_the_human_is_free()
-> Result<(), Box<dyn Error>> {
    let folder = fresh!("overview-retire")?;
    assert!(told(&folder, None, &["init"])?.0);
    let (_, made, _) = told(
        &folder,
        None,
        &["add", "goal", "Cut the import time", "--criterion", "under 2 s"],
    )?;
    let goal = added(&made)?;
    let body = format!("{goal} open: nothing found yet ({goal})");
    let (done, made, complained) = told(&folder, Some("bot"), &["add", "summary", "State", "--body", &body])?;
    assert!(done, "{complained}");
    let whole = added(&made)?;
    let link = format!("supersedes:{whole}");
    let refused = format!(
        "error: {whole} is the summary of the whole project, which only another summary of the whole project \
         supersedes: add that without --area, each line ending with the ids it rests on, like (g-1a2b, f-31cq)"
    );
    let retire = [
        "add",
        "summary",
        "retire",
        "--body",
        "no ids",
        "--area",
        "q2",
        "--supersedes",
        &whole,
    ];
    let (done, _, complained) = told(&folder, Some("bot"), &retire)?;
    assert!(!done);
    assert!(complained.starts_with(&refused), "{complained}");
    let linked = [
        "add", "summary", "retire", "--body", "no ids", "--area", "q2", "--link", &link,
    ];
    let (done, _, complained) = told(&folder, Some("bot"), &linked)?;
    assert!(!done);
    assert!(complained.starts_with(&refused), "{complained}");
    let (done, made, complained) = told(
        &folder,
        Some("bot"),
        &["add", "summary", "Q2", "--body", "no ids", "--area", "q2"],
    )?;
    assert!(done, "{complained}");
    let area = added(&made)?;
    let (done, _, complained) = told(&folder, Some("bot"), &["update", &area, "--link", &link])?;
    assert!(!done);
    assert!(complained.starts_with(&refused), "{complained}");
    let empty = "error: the summary of the project has no line: give it --body, one line per goal, each ending with \
                 the ids it rests on, like (g-1a2b, f-31cq)";
    for bare in [&["add", "summary", "S10"][..], &["add", "summary", "S10", "--body", ""]] {
        let (done, _, complained) = told(&folder, Some("bot"), bare)?;
        assert!(!done, "{bare:?}");
        assert!(complained.starts_with(empty), "{complained}");
    }
    let (_, shown, _) = told(&folder, None, &["show", &whole])?;
    assert!(shown.contains(" summary current "), "{shown}");
    let (done, _, complained) = told(&folder, None, &retire)?;
    assert!(done, "{complained}");
    let (done, _, complained) = told(&folder, None, &["add", "summary", "S11"])?;
    assert!(done, "{complained}");
    Ok(())
}
