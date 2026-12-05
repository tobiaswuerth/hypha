use std::error::Error;
use std::fs;
use std::path::Path;

use hypha_domain::answers::Code;
use hypha_store::{default_playbook, keep_playbook, playbook_exists, playbook_file, playbook_names, set_default};
use hypha_testkit::fresh;

#[test]
fn a_playbook_is_kept_in_a_file_of_its_name_in_the_playbooks_folder_of_the_home() -> Result<(), Box<dyn Error>> {
    let home = fresh!("playbooks-keep")?;
    let path = keep_playbook(&home, "fast", "[policy]\nreviews = 3\n")?;
    assert_eq!(path, home.join("playbooks").join("fast.txt"));
    assert_eq!(fs::read_to_string(&path)?, "[policy]\nreviews = 3\n");
    assert_eq!(
        playbook_file(&home, "fast")?,
        Some("[policy]\nreviews = 3\n".to_owned())
    );
    assert!(playbook_exists(&home, "fast")?);
    assert!(!playbook_exists(&home, "slow")?);
    assert_eq!(playbook_file(&home, "slow")?, None);
    let left: Vec<String> = fs::read_dir(home.join("playbooks"))?
        .map(|entry| entry.map(|entry| entry.file_name().to_string_lossy().into_owned()))
        .collect::<Result<_, _>>()?;
    assert_eq!(left, ["fast.txt"]);
    keep_playbook(&home, "fast", "[drive]\nagents = 2\n")?;
    assert_eq!(playbook_file(&home, "fast")?, Some("[drive]\nagents = 2\n".to_owned()));
    Ok(())
}

#[test]
fn the_names_list_the_playbook_files_in_order_and_ignore_what_is_none() -> Result<(), Box<dyn Error>> {
    let home = fresh!("playbooks-names")?;
    assert_eq!(playbook_names(&home)?, Vec::<String>::new());
    for name in ["slow", "fast"] {
        keep_playbook(&home, name, "")?;
    }
    let folder = home.join("playbooks");
    fs::write(folder.join("notes.md"), "")?;
    fs::write(folder.join("two words.txt"), "")?;
    fs::create_dir(folder.join("nested.txt"))?;
    set_default(&home, "fast")?;
    assert_eq!(playbook_names(&home)?, ["fast", "slow"]);
    Ok(())
}

#[test]
fn the_default_is_a_name_that_is_kept_beside_the_playbooks() -> Result<(), Box<dyn Error>> {
    let home = fresh!("playbooks-default")?;
    assert_eq!(default_playbook(&home)?, None);
    keep_playbook(&home, "fast", "")?;
    set_default(&home, "fast")?;
    assert_eq!(default_playbook(&home)?, Some("fast".to_owned()));
    assert_eq!(fs::read_to_string(home.join("playbooks").join("default"))?, "fast\n");
    keep_playbook(&home, "slow", "")?;
    set_default(&home, "slow")?;
    assert_eq!(default_playbook(&home)?, Some("slow".to_owned()));
    fs::write(home.join("playbooks").join("default"), "\n")?;
    assert_eq!(default_playbook(&home)?, None);
    Ok(())
}

#[test]
fn a_name_that_is_no_word_reaches_no_other_folder() -> Result<(), Box<dyn Error>> {
    let home = fresh!("playbooks-names-refused")?;
    for bad in ["../x", "a/b", "a.b", "", "a b"] {
        let said = format!("{bad:?} cannot name a playbook: use 1 to 32 letters, digits, - or _");
        for refused in [
            keep_playbook(&home, bad, "").err(),
            playbook_file(&home, bad).err(),
            set_default(&home, bad).err(),
            playbook_exists(&home, bad).err(),
        ] {
            let failure = refused.ok_or("a bad name was taken")?;
            assert_eq!((failure.code, failure.message), (Code::Argument, said.clone()));
        }
    }
    assert!(!home.join("x.txt").exists());
    Ok(())
}

#[test]
fn a_home_that_is_empty_keeps_no_playbooks() -> Result<(), Box<dyn Error>> {
    let nowhere = Path::new("");
    assert_eq!(playbook_names(nowhere)?, Vec::<String>::new());
    assert_eq!(default_playbook(nowhere)?, None);
    for refused in [
        keep_playbook(nowhere, "fast", "").err(),
        playbook_file(nowhere, "fast").err(),
        set_default(nowhere, "fast").err(),
        playbook_exists(nowhere, "fast").err(),
    ] {
        let failure = refused.ok_or("an empty home kept a playbook")?;
        assert_eq!(
            (failure.code, failure.message),
            (
                Code::Missing,
                "no home folder keeps playbooks: set HYPHA_HOME to a folder".to_owned()
            )
        );
    }
    Ok(())
}

#[test]
fn a_file_that_cannot_be_made_or_read_fails_with_its_path() -> Result<(), Box<dyn Error>> {
    let home = fresh!("playbooks-blocked")?;
    fs::write(home.join("playbooks"), "")?;
    for failure in [
        keep_playbook(&home, "fast", "").err(),
        playbook_names(&home).err(),
        set_default(&home, "fast").err(),
    ] {
        assert_eq!(failure.ok_or("wrote below a file")?.code, Code::Storage);
    }
    fs::remove_file(home.join("playbooks"))?;
    fs::create_dir_all(home.join("playbooks").join("fast.txt"))?;
    fs::create_dir_all(home.join("playbooks").join("default"))?;
    assert_eq!(
        playbook_file(&home, "fast").err().map(|failure| failure.code),
        Some(Code::Storage)
    );
    assert_eq!(
        default_playbook(&home).err().map(|failure| failure.code),
        Some(Code::Storage)
    );
    Ok(())
}
