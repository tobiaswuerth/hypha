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
