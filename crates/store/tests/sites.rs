use std::error::Error;
use std::fs;

use hypha_domain::answers::Code;
use hypha_domain::health::{JOURNAL, LEAST_SQLITE};
use hypha_store::{FILE, FOLDER, create, find, sqlite};
use hypha_testkit::fresh;

const BASE: &str = env!("CARGO_TARGET_TMPDIR");

#[test]
fn a_created_store_is_a_file_in_the_projects_folder_and_shares_its_journal() -> Result<(), Box<dyn Error>> {
    let project = fresh(BASE, "created")?;
    let site = create(&project)?;
    assert_eq!(site.store, project.join(FOLDER).join(FILE));
    assert!(site.store.is_file());
    assert_eq!(site.journal, JOURNAL);
    assert_eq!(site.project, project);
    Ok(())
}

#[test]
fn a_project_is_not_created_twice() -> Result<(), Box<dyn Error>> {
    let project = fresh(BASE, "twice")?;
    create(&project)?;
    let failure = create(&project).err().ok_or("the second creation passed")?;
    assert_eq!(failure.code, Code::Exists);
    assert!(
        failure
            .message
            .ends_with("already holds a project: run `hypha orient` there")
    );
    Ok(())
}

#[test]
fn a_folder_left_without_its_store_gets_one() -> Result<(), Box<dyn Error>> {
    let project = fresh(BASE, "left")?;
    fs::create_dir(project.join(FOLDER))?;
    assert_eq!(find(&project).err().map(|failure| failure.code), Some(Code::Missing));
    let created = create(&project)?;
    assert_eq!(find(&project)?, created);
    Ok(())
}

#[test]
fn a_store_is_not_created_in_a_folder_that_does_not_exist() -> Result<(), Box<dyn Error>> {
    let absent = fresh(BASE, "absent")?.join("nowhere");
    let failure = create(&absent).err().ok_or("a store was created in no folder")?;
    assert_eq!(failure.code, Code::Storage);
    assert!(failure.message.starts_with(&absent.join(FOLDER).display().to_string()));
    Ok(())
}

#[test]
fn a_project_is_found_from_a_folder_below_it() -> Result<(), Box<dyn Error>> {
    let project = fresh(BASE, "below")?;
    let created = create(&project)?;
    let deeper = project.join("src").join("deeper");
    fs::create_dir_all(&deeper)?;
    assert_eq!(find(&deeper)?, created);
    Ok(())
}

#[test]
fn a_folder_without_a_project_says_how_to_start_one() -> Result<(), Box<dyn Error>> {
    let empty = fresh(BASE, "empty")?;
    let failure = find(&empty).err().ok_or("a project was found in an empty folder")?;
    assert_eq!(failure.code, Code::Missing);
    assert!(failure.message.ends_with("run `hypha init` in the project's folder"));
    Ok(())
}

#[test]
fn a_file_that_is_no_database_is_refused_with_its_path() -> Result<(), Box<dyn Error>> {
    let project = fresh(BASE, "garbage")?;
    let store = project.join(FOLDER).join(FILE);
    fs::create_dir(project.join(FOLDER))?;
    fs::write(&store, "this is no database ".repeat(64))?;
    let failure = find(&project).err().ok_or("a text file was opened as a store")?;
    assert_eq!(failure.code, Code::Storage);
    assert!(failure.message.starts_with(&store.display().to_string()));
    Ok(())
}

#[test]
fn the_bundled_sqlite_is_new_enough() {
    assert!(sqlite() >= LEAST_SQLITE);
}
