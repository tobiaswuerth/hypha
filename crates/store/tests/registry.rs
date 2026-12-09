use std::error::Error;
use std::fs;
use std::path::{Path, PathBuf};

use hypha_domain::answers::Code;
use hypha_store::{default_arrangement, delist, enlist, keep_default_arrangement, known, templates_file};
use hypha_testkit::fresh;

fn project(name: &str) -> PathBuf {
    PathBuf::from(format!("/home/me/{name}"))
}

#[test]
fn without_a_registry_no_project_is_known() -> Result<(), Box<dyn Error>> {
    let registry = fresh!("registry-none")?.join("projects.txt");
    assert_eq!(known(&registry)?, Vec::<PathBuf>::new());
    assert!(!registry.exists());
    Ok(())
}

#[test]
fn a_project_is_listed_once_and_in_the_order_it_came() -> Result<(), Box<dyn Error>> {
    let registry = fresh!("registry")?.join("deeper").join("projects.txt");
    assert_eq!(enlist(&registry, &project("shop"))?, [project("shop")]);
    assert_eq!(enlist(&registry, &project("blog"))?, [project("shop"), project("blog")]);
    assert_eq!(enlist(&registry, &project("shop"))?, [project("shop"), project("blog")]);
    assert_eq!(known(&registry)?, [project("shop"), project("blog")]);
    Ok(())
}

#[test]
fn a_folder_spelled_another_way_is_the_project_already_listed() -> Result<(), Box<dyn Error>> {
    let folder = fresh!("registry-spelled")?;
    let registry = folder.join("projects.txt");
    let shop = folder.join("shop");
    fs::create_dir_all(shop.join("src"))?;
    let detour = shop.join("src").join("..");
    assert_ne!(detour, shop);
    let only = core::slice::from_ref(&shop);
    assert_eq!(enlist(&registry, &shop)?, only);
    assert_eq!(enlist(&registry, &detour)?, only);
    assert_eq!(known(&registry)?, only);
    Ok(())
}

#[test]
fn a_project_leaves_the_list_and_one_that_is_not_listed_changes_nothing() -> Result<(), Box<dyn Error>> {
    let registry = fresh!("registry-delist")?.join("projects.txt");
    enlist(&registry, &project("shop"))?;
    enlist(&registry, &project("blog"))?;
    assert_eq!(delist(&registry, &project("shop"))?, [project("blog")]);
    assert_eq!(delist(&registry, &project("shop"))?, [project("blog")]);
    assert_eq!(delist(&registry, &project("blog"))?, Vec::<PathBuf>::new());
    assert_eq!(known(&registry)?, Vec::<PathBuf>::new());
    Ok(())
}

#[test]
fn blank_lines_of_the_registry_are_skipped() -> Result<(), Box<dyn Error>> {
    let registry = fresh!("registry-blank")?.join("projects.txt");
    fs::write(&registry, "/home/me/shop\n\n  \n/home/me/blog\n")?;
    assert_eq!(known(&registry)?, [project("shop"), project("blog")]);
    Ok(())
}

#[test]
fn a_registry_that_cannot_be_read_or_written_fails_with_its_path() -> Result<(), Box<dyn Error>> {
    let folder = fresh!("registry-broken")?;
    let unreadable = folder.join("folder.txt");
    fs::create_dir(&unreadable)?;
    let failure = known(&unreadable).err().ok_or("read a folder as a registry")?;
    assert_eq!(failure.code, Code::Storage);
    assert!(
        failure.message.starts_with(&unreadable.display().to_string()),
        "{}",
        failure.message
    );
    let blocked = folder.join("file.txt");
    fs::write(&blocked, "")?;
    let under = blocked.join("projects.txt");
    let failure = enlist(&under, &project("shop")).err().ok_or("wrote below a file")?;
    assert_eq!(failure.code, Code::Storage);
    assert!(
        failure.message.starts_with(&blocked.display().to_string()),
        "{}",
        failure.message
    );
    Ok(())
}

#[test]
fn without_a_home_nothing_beside_the_registry_is_read_or_written_in_the_working_folder() -> Result<(), Box<dyn Error>> {
    let homeless = Path::new("");
    assert_eq!(known(homeless)?, Vec::<PathBuf>::new());
    assert_eq!(default_arrangement(homeless)?, None);
    assert_eq!(templates_file(homeless)?, "");
    let listed = enlist(homeless, &project("shop"))
        .err()
        .ok_or("listed a project without a home")?;
    let kept = keep_default_arrangement(homeless, "{}")
        .err()
        .ok_or("kept a default layout without a home")?;
    for (failure, what) in [
        (listed, "the projects hypha serve lists"),
        (kept, "your default layout"),
    ] {
        assert_eq!(failure.code, Code::Missing);
        assert_eq!(
            failure.message,
            format!("no home folder keeps {what}: set HYPHA_HOME to a folder")
        );
    }
    Ok(())
}
