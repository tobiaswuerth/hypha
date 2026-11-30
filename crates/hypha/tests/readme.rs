use std::error::Error;
use std::fs;
use std::path::Path;

use hypha_app::VERBS;

const ROW: &str = "| `hypha ";

#[test]
fn the_readme_lists_the_commands_of_the_table_and_no_other() -> Result<(), Box<dyn Error>> {
    let readme = fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../README.md"))?;
    let listed: Vec<&str> = readme.lines().filter(|line| line.starts_with(ROW)).collect();
    let expected: Vec<String> = VERBS
        .iter()
        .map(|verb| {
            let readers = if verb.agents { "agents and you" } else { "you" };
            format!("{ROW}{}` | {} | {readers} |", verb.name, verb.summary)
        })
        .collect();
    assert_eq!(listed, expected);
    Ok(())
}
