use std::error::Error;
use std::fs;

use hypha_domain::answers::Code;
use hypha_store::{BRIEFS, FOLDER, create, drop_brief, keep_brief};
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
