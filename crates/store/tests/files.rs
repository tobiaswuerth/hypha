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
fn a_file_is_put_into_the_folders_it_names_once_they_are_made() -> Result<(), Box<dyn Error>> {
    let folder = fresh!("nested")?;
    let path = folder.join(".claude").join("settings.json");
    put(&path, "{}\n")?;
    assert_eq!(text(&path)?.as_deref(), Some("{}\n"));
    Ok(())
}

#[test]
fn a_file_that_cannot_be_read_or_written_fails_with_its_path() -> Result<(), Box<dyn Error>> {
    let folder = fresh!("unwritable")?;
    let unread = text(&folder).err().ok_or("read a folder as a file")?;
    assert_eq!(unread.code, Code::Storage);
    assert!(unread.message.starts_with(&folder.display().to_string()));
    let file = folder.join("AGENTS.md");
    put(&file, "# Rules\n")?;
    let under_a_file = file.join("settings.json");
    let unwritten = put(&under_a_file, "{}\n").err().ok_or("wrote under a file")?;
    assert_eq!(unwritten.code, Code::Storage);
    assert!(unwritten.message.starts_with(&under_a_file.display().to_string()));
    Ok(())
}
