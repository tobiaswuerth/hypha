use std::error::Error;
use std::fs;
use std::path::Path;

use hypha_domain::answers::Code;
use hypha_store::{
    ARRANGEMENT, FOLDER, create, default_arrangement, drop_project_arrangement, keep_default_arrangement,
    keep_project_arrangement, project_arrangement,
};
use hypha_testkit::fresh;

fn names(folder: &Path) -> Result<Vec<String>, Box<dyn Error>> {
    let mut left: Vec<String> = fs::read_dir(folder)?
        .map(|entry| entry.map(|entry| entry.file_name().to_string_lossy().into_owned()))
        .collect::<Result<_, _>>()?;
    left.sort();
    Ok(left)
}

#[test]
fn the_default_is_none_until_one_is_kept_and_a_read_creates_nothing() -> Result<(), Box<dyn Error>> {
    let home = fresh!("arrangement-default")?.join("deeper");
    let registry = home.join("projects");
    assert_eq!(default_arrangement(&registry)?, None);
    assert!(!home.exists());
    keep_default_arrangement(&registry, "{\"a\":1}")?;
    assert_eq!(fs::read_to_string(home.join(ARRANGEMENT))?, "{\"a\":1}");
    assert_eq!(default_arrangement(&registry)?, Some("{\"a\":1}".to_owned()));
    keep_default_arrangement(&registry, "{\"a\":2}")?;
    assert_eq!(default_arrangement(&registry)?, Some("{\"a\":2}".to_owned()));
    assert_eq!(names(&home)?, [ARRANGEMENT]);
    Ok(())
}

#[test]
fn a_project_keeps_its_layout_in_its_own_folder_until_it_drops_it() -> Result<(), Box<dyn Error>> {
    let site = create(&fresh!("arrangement-project")?)?;
    assert_eq!(project_arrangement(&site)?, None);
    keep_project_arrangement(&site, "{\"b\":1}")?;
    let path = site.project.join(FOLDER).join(ARRANGEMENT);
    assert_eq!(fs::read_to_string(&path)?, "{\"b\":1}");
    assert_eq!(project_arrangement(&site)?, Some("{\"b\":1}".to_owned()));
    keep_project_arrangement(&site, "{\"b\":2}")?;
    assert_eq!(project_arrangement(&site)?, Some("{\"b\":2}".to_owned()));
    let left = names(&site.project.join(FOLDER))?;
    assert!(!left.iter().any(|name| name.ends_with("hypha-new")), "{left:?}");
    drop_project_arrangement(&site)?;
    assert!(!path.exists());
    assert_eq!(project_arrangement(&site)?, None);
    drop_project_arrangement(&site)?;
    Ok(())
}

#[test]
fn a_layout_that_cannot_be_read_written_or_dropped_fails_with_its_path() -> Result<(), Box<dyn Error>> {
    let site = create(&fresh!("arrangement-blocked")?)?;
    let path = site.project.join(FOLDER).join(ARRANGEMENT);
    fs::create_dir(&path)?;
    let unread = project_arrangement(&site).err().ok_or("read a folder")?;
    assert_eq!(unread.code, Code::Storage);
    let undropped = drop_project_arrangement(&site).err().ok_or("dropped a folder")?;
    assert_eq!(undropped.code, Code::Storage);
    let unkept = keep_project_arrangement(&site, "{}")
        .err()
        .ok_or("kept over a folder")?;
    assert_eq!(unkept.code, Code::Storage);
    let home = fresh!("arrangement-home-blocked")?;
    let blocked = home.join("file");
    fs::write(&blocked, "")?;
    let unmade = keep_default_arrangement(&blocked.join("projects"), "{}")
        .err()
        .ok_or("made a file below a file")?;
    assert_eq!(unmade.code, Code::Storage);
    Ok(())
}
