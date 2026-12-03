use std::error::Error;
use std::fs;

use hypha_domain::answers::Code;
use hypha_store::{BRIEFS, FOLDER, ROLES, create, drop_brief, drop_role, keep_brief, keep_role, keep_tools, role_file};
use hypha_testkit::fresh;

#[test]
fn a_brief_lies_beside_the_store_from_the_start_of_its_run_to_its_end() -> Result<(), Box<dyn Error>> {
    let site = create(&fresh!("briefs")?)?;
    let path = keep_brief(&site, "a", "Do it\n")?;
    assert_eq!(path, site.project.join(FOLDER).join(BRIEFS).join("a.md"));
    assert_eq!(fs::read_to_string(&path)?, "Do it\n");
    assert_eq!(keep_brief(&site, "a", "Do it again\n")?, path);
    assert_eq!(fs::read_to_string(&path)?, "Do it again\n");
    let left: Vec<String> = fs::read_dir(site.store.with_file_name(BRIEFS))?
        .map(|entry| entry.map(|entry| entry.file_name().to_string_lossy().into_owned()))
        .collect::<Result<_, _>>()?;
    assert_eq!(left, ["a.md"]);
    drop_brief(&site, "a")?;
    assert!(!path.exists());
    drop_brief(&site, "a")?;
    Ok(())
}

#[test]
fn a_brief_fails_with_its_folder_when_that_cannot_be_made() -> Result<(), Box<dyn Error>> {
    let site = create(&fresh!("briefs-blocked")?)?;
    let folder = site.store.with_file_name(BRIEFS);
    fs::write(&folder, "")?;
    let failure = keep_brief(&site, "a", "Do it\n")
        .err()
        .ok_or("kept a brief inside a file")?;
    assert_eq!(failure.code, Code::Storage);
    assert!(
        failure.message.starts_with(&folder.display().to_string()),
        "{}",
        failure.message
    );
    Ok(())
}

#[test]
fn a_tools_file_lies_beside_the_brief_and_goes_with_it() -> Result<(), Box<dyn Error>> {
    let site = create(&fresh!("tools")?)?;
    let brief = keep_brief(&site, "a", "Do it\n")?;
    let tools = keep_tools(&site, "a", "{}\n")?;
    assert_eq!(tools, site.project.join(FOLDER).join(BRIEFS).join("a.json"));
    assert_eq!(fs::read_to_string(&tools)?, "{}\n");
    drop_brief(&site, "a")?;
    assert!(!brief.exists());
    assert!(!tools.exists());
    Ok(())
}

#[test]
fn a_role_is_none_until_one_is_kept_and_is_gone_once_dropped() -> Result<(), Box<dyn Error>> {
    let site = create(&fresh!("roles")?)?;
    assert_eq!(role_file(&site, "work")?, None);
    let path = keep_role(&site, "work", "model: small\n---\nGo\n")?;
    assert_eq!(path, site.project.join(FOLDER).join(ROLES).join("work.md"));
    assert_eq!(role_file(&site, "work")?, Some("model: small\n---\nGo\n".to_owned()));
    keep_role(&site, "work", "Go on\n")?;
    assert_eq!(role_file(&site, "work")?, Some("Go on\n".to_owned()));
    drop_role(&site, "work")?;
    assert_eq!(role_file(&site, "work")?, None);
    drop_role(&site, "work")?;
    Ok(())
}

#[test]
fn a_role_that_cannot_be_read_fails_with_its_path() -> Result<(), Box<dyn Error>> {
    let site = create(&fresh!("roles-unreadable")?)?;
    let path = keep_role(&site, "work", "Go\n")?;
    fs::remove_file(&path)?;
    fs::create_dir(&path)?;
    let failure = role_file(&site, "work").err().ok_or("read a folder as a role")?;
    assert_eq!(failure.code, Code::Storage);
    assert!(
        failure.message.starts_with(&path.display().to_string()),
        "{}",
        failure.message
    );
    Ok(())
}
