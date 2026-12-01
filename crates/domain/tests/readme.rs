use std::error::Error;
use std::fs;
use std::path::Path;

use hypha_domain::answers::{CODES, Code};

const SECTION: &str = "## Failure codes";
const ROW: &str = "| `";

#[test]
fn the_readme_lists_every_failure_code_in_order_and_no_other() -> Result<(), Box<dyn Error>> {
    let readme = fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../README.md"))?;
    let (_, section) = readme
        .split_once(SECTION)
        .ok_or("README.md has no section \"## Failure codes\": add it with a row for each code of CODES")?;
    let listed: Vec<&str> = section
        .lines()
        .skip_while(|line| !line.starts_with(ROW))
        .take_while(|line| line.starts_with(ROW))
        .filter_map(|line| line.strip_prefix(ROW)?.split_once('`'))
        .map(|(code, _)| code)
        .collect();
    assert_eq!(listed, CODES.map(Code::name));
    Ok(())
}
