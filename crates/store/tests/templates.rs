use std::error::Error;
use std::fs;

use hypha_domain::answers::Code;
use hypha_domain::drive::plain_name;
use hypha_domain::templates::{FILE, templates};
use hypha_store::{DEFAULT_TEMPLATES, templates_file};
use hypha_testkit::fresh;

#[test]
fn the_defaults_are_a_valid_file() -> Result<(), Box<dyn Error>> {
    let names: Vec<String> = templates(DEFAULT_TEMPLATES)?
        .into_iter()
        .map(|each| each.name)
        .collect();
    assert_eq!(names.len(), 10);
    assert!(names.iter().all(|name| plain_name(name)));
    Ok(())
}

#[test]
fn a_missing_file_reads_as_empty_and_is_not_created() -> Result<(), Box<dyn Error>> {
    let home = fresh!("templates-new")?.join("deeper");
    let registry = home.join("projects");
    assert_eq!(templates_file(&registry)?, "");
    assert!(!home.exists());
    Ok(())
}

#[test]
fn an_existing_file_is_read_and_never_rewritten() -> Result<(), Box<dyn Error>> {
    let home = fresh!("templates-kept")?;
    fs::write(home.join(FILE), "[mine]\nagent {brief}\n")?;
    assert_eq!(templates_file(&home.join("projects"))?, "[mine]\nagent {brief}\n");
    fs::write(home.join(FILE), "")?;
    assert_eq!(templates_file(&home.join("projects"))?, "");
    assert_eq!(fs::read_to_string(home.join(FILE))?, "");
    Ok(())
}

#[test]
fn a_file_that_cannot_be_read_fails_with_its_path_and_the_fix() -> Result<(), Box<dyn Error>> {
    let home = fresh!("templates-blocked")?;
    fs::create_dir(home.join(FILE))?;
    let unread = templates_file(&home.join("projects")).err().ok_or("read a folder")?;
    assert_eq!(unread.code, Code::Storage);
    assert!(unread.message.contains(FILE), "{}", unread.message);
    assert!(
        unread.message.contains("must be a readable UTF-8 text file"),
        "{}",
        unread.message
    );
    let bytes = fresh!("templates-bytes")?;
    fs::write(bytes.join(FILE), [0xff, 0xfe, 0x41])?;
    let odd = templates_file(&bytes.join("projects")).err().ok_or("read bytes")?;
    assert_eq!(odd.code, Code::Storage);
    assert!(
        odd.message.contains("must be a readable UTF-8 text file"),
        "{}",
        odd.message
    );
    Ok(())
}
