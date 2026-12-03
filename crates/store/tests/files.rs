use std::error::Error;

use hypha_domain::answers::Code;
use hypha_store::{put, text};
use hypha_testkit::fresh;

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
