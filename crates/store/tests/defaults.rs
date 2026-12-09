use std::error::Error;
use std::fs;
use std::path::Path;

use hypha_domain::answers::Code;
use hypha_store::{default_drive, keep_default_drive};
use hypha_testkit::fresh;

#[test]
fn the_default_drive_is_kept_in_the_home_folder_and_read_back() -> Result<(), Box<dyn Error>> {
    let home = fresh!("defaults-home")?.join("deeper");
    assert_eq!(default_drive(&home)?, None);
    let path = keep_default_drive(&home, "agents = 2\n")?;
    assert_eq!(path, home.join("drive.txt"));
    assert_eq!(default_drive(&home)?, Some("agents = 2\n".to_owned()));
    keep_default_drive(&home, "agents = 3\n")?;
    assert_eq!(fs::read_to_string(&path)?, "agents = 3\n");
    Ok(())
}

#[test]
fn without_a_home_folder_there_is_no_default_and_none_can_be_kept() -> Result<(), Box<dyn Error>> {
    assert_eq!(default_drive(Path::new(""))?, None);
    let failure = keep_default_drive(Path::new(""), "agents = 2\n")
        .err()
        .ok_or("kept without a home")?;
    assert_eq!(failure.code, Code::Missing);
    assert!(failure.message.contains("set HYPHA_HOME"), "{}", failure.message);
    Ok(())
}
