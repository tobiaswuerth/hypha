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
    assert_eq!(names.len(), 4);
    assert!(names.iter().all(|name| plain_name(name)));
    Ok(())
}

#[test]
fn a_missing_file_is_created_with_the_defaults_beside_the_registry() -> Result<(), Box<dyn Error>> {
    let home = fresh!("templates-new")?.join("deeper");
    let registry = home.join("projects");
    assert_eq!(templates_file(&registry)?, DEFAULT_TEMPLATES);
    assert_eq!(fs::read_to_string(home.join(FILE))?, DEFAULT_TEMPLATES);
    let left: Vec<String> = fs::read_dir(&home)?
        .map(|entry| entry.map(|entry| entry.file_name().to_string_lossy().into_owned()))
        .collect::<Result<_, _>>()?;
    assert_eq!(left, [FILE]);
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
fn a_file_that_cannot_be_made_or_read_fails_with_its_path() -> Result<(), Box<dyn Error>> {
    let home = fresh!("templates-blocked")?;
    fs::create_dir(home.join(FILE))?;
    let unread = templates_file(&home.join("projects")).err().ok_or("read a folder")?;
    assert_eq!(unread.code, Code::Storage);
    let blocked = home.join("file");
    fs::write(&blocked, "")?;
    let unmade = templates_file(&blocked.join("projects"))
        .err()
        .ok_or("made a file below a file")?;
    assert_eq!(unmade.code, Code::Storage);
    Ok(())
}
