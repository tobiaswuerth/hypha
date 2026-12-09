use std::error::Error;
use std::fs;
use std::path::Path;

use hypha_app::{enlist_here, known};
use hypha_domain::answers::Code;
use hypha_store::create;
use hypha_testkit::fresh;

fn damaged(project: &Path) -> Result<(), Box<dyn Error>> {
    let kept = project.join(".hypha");
    fs::remove_dir_all(&kept)?;
    fs::create_dir(&kept)?;
    fs::write(kept.join("store.db"), "not a database")?;
    Ok(())
}

#[test]
fn a_folder_is_listed_when_it_holds_a_project_and_passed_over_when_it_holds_none() -> Result<(), Box<dyn Error>> {
    let registry = fresh!("registry-home")?.join("projects");
    let bare = fresh!("registry-bare")?;
    enlist_here(&registry, &bare)?;
    assert!(!registry.exists());
    let project = fresh!("registry-project")?;
    create(&project)?;
    enlist_here(&registry, &project)?;
    assert_eq!(known(&registry)?, [project]);
    Ok(())
}

#[test]
fn a_project_whose_store_cannot_be_opened_is_not_listed_and_the_failure_says_why() -> Result<(), Box<dyn Error>> {
    let registry = fresh!("registry-damaged-home")?.join("projects");
    let project = fresh!("registry-damaged")?;
    create(&project)?;
    damaged(&project)?;
    let failure = enlist_here(&registry, &project)
        .err()
        .ok_or("listed a project whose store cannot be opened")?;
    assert_eq!(failure.code, Code::Storage, "{}", failure.message);
    assert!(failure.message.contains("store.db"), "{}", failure.message);
    assert!(!registry.exists());
    Ok(())
}
