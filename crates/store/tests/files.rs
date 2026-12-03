use std::error::Error;

use hypha_domain::answers::Code;
use hypha_store::{BRIEFS, FOLDER, create, drop_brief, keep_brief, put, text};
use hypha_testkit::fresh;

#[test]
fn a_brief_lies_beside_the_store_from_the_start_of_its_run_to_its_end() -> Result<(), Box<dyn Error>> {
    let site = create(&fresh!("briefs")?)?;
    let path = keep_brief(&site, "a", "Do it\n")?;
    assert_eq!(path, site.project.join(FOLDER).join(BRIEFS).join("a.md"));
    assert_eq!(text(&path)?.as_deref(), Some("Do it\n"));
    assert_eq!(keep_brief(&site, "a", "Do it again\n")?, path);
    assert_eq!(text(&path)?.as_deref(), Some("Do it again\n"));
    drop_brief(&site, "a")?;
    assert_eq!(text(&path)?, None);
    drop_brief(&site, "a")?;
    Ok(())
}

#[test]
fn a_brief_fails_with_its_folder_when_that_cannot_be_made() -> Result<(), Box<dyn Error>> {
    let site = create(&fresh!("briefs-blocked")?)?;
    let folder = site.store.with_file_name(BRIEFS);
    std::fs::write(&folder, "")?;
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
fn a_text_file_is_read_whole_and_replaced_whole() -> Result<(), Box<dyn Error>> {
    let folder = fresh!("texts")?;
    let path = folder.join("AGENTS.md");
    assert_eq!(text(&path)?, None);
    put(&path, "# Rules\n")?;
    assert_eq!(text(&path)?.as_deref(), Some("# Rules\n"));
    put(&path, "# Rules\n\nBe kind.\n")?;
    assert_eq!(text(&path)?.as_deref(), Some("# Rules\n\nBe kind.\n"));
    let left: Vec<String> = std::fs::read_dir(&folder)?
        .map(|entry| entry.map(|entry| entry.file_name().to_string_lossy().into_owned()))
        .collect::<Result<_, _>>()?;
    assert_eq!(left, ["AGENTS.md"]);
    Ok(())
}

#[test]
fn a_file_that_cannot_be_read_or_written_fails_with_its_path() -> Result<(), Box<dyn Error>> {
    let folder = fresh!("unwritable")?;
    let unread = text(&folder).err().ok_or("read a folder as a file")?;
    assert_eq!(unread.code, Code::Storage);
    assert!(unread.message.starts_with(&folder.display().to_string()));
    let nowhere = folder.join("missing").join("AGENTS.md");
    let unwritten = put(&nowhere, "# Rules\n").err().ok_or("wrote into a missing folder")?;
    assert_eq!(unwritten.code, Code::Storage);
    Ok(())
}
