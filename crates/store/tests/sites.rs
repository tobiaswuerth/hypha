use std::error::Error;
use std::fs;
use std::path::Path;

use hypha_domain::answers::Code;
use hypha_domain::health::{JOURNAL, LEAST_SQLITE};
use hypha_store::{FILE, FOLDER, IGNORE, IGNORED, create, find, sqlite};
use hypha_testkit::fresh;

fn checkout(main: &Path, name: &str, pointer: &str) -> Result<(), Box<dyn Error>> {
    let worktree = main.parent().ok_or("the main checkout has no parent")?.join(name);
    fs::create_dir_all(main.join(".git").join("worktrees").join(name))?;
    fs::create_dir_all(&worktree)?;
    fs::write(worktree.join(".git"), format!("gitdir: {pointer}\n"))?;
    Ok(())
}

#[test]
fn a_created_store_is_a_file_in_the_projects_folder_and_shares_its_journal() -> Result<(), Box<dyn Error>> {
    let project = fresh!("created")?;
    let site = create(&project)?;
    assert_eq!(site.store, project.join(FOLDER).join(FILE));
    assert!(site.store.is_file());
    assert_eq!(site.journal, JOURNAL);
    assert_eq!(site.project, project);
    Ok(())
}

#[test]
fn a_created_store_keeps_its_folder_out_of_git() -> Result<(), Box<dyn Error>> {
    let project = fresh!("ignored")?;
    create(&project)?;
    assert_eq!(fs::read_to_string(project.join(FOLDER).join(IGNORE))?, IGNORED);
    assert_eq!(IGNORED, "*\n");
    Ok(())
}

#[test]
fn a_project_is_not_created_twice() -> Result<(), Box<dyn Error>> {
    let project = fresh!("twice")?;
    create(&project)?;
    let failure = create(&project).err().ok_or("the second creation passed")?;
    assert_eq!(failure.code, Code::Exists);
    assert!(
        failure
            .message
            .ends_with("already holds a project: open it in the view, or run hypha status there")
    );
    Ok(())
}

#[test]
fn a_folder_left_without_its_store_gets_one() -> Result<(), Box<dyn Error>> {
    let project = fresh!("left")?;
    fs::create_dir(project.join(FOLDER))?;
    assert_eq!(find(&project).err().map(|failure| failure.code), Some(Code::Missing));
    let created = create(&project)?;
    assert_eq!(find(&project)?, created);
    Ok(())
}

#[test]
fn a_store_is_not_created_in_a_folder_that_does_not_exist() -> Result<(), Box<dyn Error>> {
    let absent = fresh!("absent")?.join("nowhere");
    let failure = create(&absent).err().ok_or("a store was created in no folder")?;
    assert_eq!(failure.code, Code::Missing);
    assert_eq!(
        failure.message,
        format!("no folder {}: create it, or check the path", absent.display())
    );
    assert!(!absent.exists());
    Ok(())
}

#[test]
fn a_file_in_the_place_of_the_store_folder_is_refused_with_its_path() -> Result<(), Box<dyn Error>> {
    let project = fresh!("filed")?;
    let folder = project.join(FOLDER);
    fs::write(&folder, "no folder")?;
    let failure = create(&project)
        .err()
        .ok_or("a store was created beside a file named .hypha")?;
    assert_eq!(failure.code, Code::Storage);
    assert!(failure.message.starts_with(&folder.display().to_string()));
    Ok(())
}

#[test]
fn a_folder_in_the_place_of_the_store_is_refused_with_its_path() -> Result<(), Box<dyn Error>> {
    let project = fresh!("blocked")?;
    let store = project.join(FOLDER).join(FILE);
    fs::create_dir_all(&store)?;
    let failure = create(&project).err().ok_or("a store was created over a folder")?;
    assert_eq!(failure.code, Code::Storage);
    assert!(failure.message.starts_with(&store.display().to_string()));
    Ok(())
}

#[test]
fn a_creation_that_fails_halfway_leaves_no_store_and_can_be_run_again() -> Result<(), Box<dyn Error>> {
    let project = fresh!("halfway")?;
    let folder = project.join(FOLDER);
    fs::create_dir_all(folder.join(IGNORE))?;
    let failure = create(&project)
        .err()
        .ok_or("a store was created beside a folder named .gitignore")?;
    assert_eq!(failure.code, Code::Storage);
    assert!(failure.message.starts_with(&folder.display().to_string()));
    assert!(!folder.join(FILE).exists());
    fs::remove_dir(folder.join(IGNORE))?;
    let created = create(&project)?;
    assert_eq!(find(&project)?, created);
    Ok(())
}

#[test]
fn a_project_is_found_from_a_folder_below_it() -> Result<(), Box<dyn Error>> {
    let project = fresh!("below")?;
    let created = create(&project)?;
    let deeper = project.join("src").join("deeper");
    fs::create_dir_all(&deeper)?;
    assert_eq!(find(&deeper)?, created);
    Ok(())
}

#[test]
fn a_folder_without_a_project_says_how_to_start_one() -> Result<(), Box<dyn Error>> {
    let empty = fresh!("empty")?;
    let failure = find(&empty).err().ok_or("a project was found in an empty folder")?;
    assert_eq!(failure.code, Code::Missing);
    assert!(failure.message.starts_with("no project in "));
    assert!(failure.message.ends_with("run hypha init in the project's folder"));
    Ok(())
}

#[test]
fn a_file_that_is_no_database_is_refused_with_its_path() -> Result<(), Box<dyn Error>> {
    let project = fresh!("garbage")?;
    let store = project.join(FOLDER).join(FILE);
    fs::create_dir(project.join(FOLDER))?;
    fs::write(&store, "this is no database ".repeat(64))?;
    let failure = find(&project).err().ok_or("a text file was opened as a store")?;
    assert_eq!(failure.code, Code::Storage);
    assert!(failure.message.starts_with(&store.display().to_string()));
    assert!(
        failure.message.ends_with(
            ": the store cannot be read: restore it from a backup, or move it away and run hypha init in the project's \
             folder to start afresh"
        ),
        "{}",
        failure.message
    );
    Ok(())
}

#[test]
fn a_worktree_with_an_absolute_gitdir_finds_the_store_of_its_main_checkout() -> Result<(), Box<dyn Error>> {
    let root = fresh!("absolute")?;
    let main = root.join("main");
    fs::create_dir_all(&main)?;
    let created = create(&main)?;
    let pointer = main.join(".git").join("worktrees").join("feature");
    checkout(&main, "feature", &pointer.display().to_string())?;
    let inner = root.join("feature").join("src");
    fs::create_dir_all(&inner)?;
    assert_eq!(find(&inner)?, created);
    assert_eq!(find(&root.join("feature"))?.project, main);
    Ok(())
}

#[test]
fn a_worktree_with_a_relative_gitdir_finds_the_store_of_its_main_checkout() -> Result<(), Box<dyn Error>> {
    let root = fresh!("relative")?;
    let main = root.join("main");
    fs::create_dir_all(&main)?;
    let created = create(&main)?;
    checkout(&main, "fix", "../main/.git/worktrees/fix")?;
    assert_eq!(find(&root.join("fix"))?, created);
    Ok(())
}

#[test]
fn a_worktree_whose_main_checkout_has_no_store_uses_its_own() -> Result<(), Box<dyn Error>> {
    let root = fresh!("own")?;
    let main = root.join("main");
    checkout(&main, "own", "../main/.git/worktrees/own")?;
    let worktree = root.join("own");
    assert_eq!(find(&worktree).err().map(|failure| failure.code), Some(Code::Missing));
    fs::create_dir_all(worktree.join(FOLDER))?;
    fs::write(worktree.join(FOLDER).join(FILE), "")?;
    assert_eq!(find(&worktree)?.project, worktree);
    Ok(())
}

#[test]
fn a_git_file_that_names_no_worktree_is_no_worktree() -> Result<(), Box<dyn Error>> {
    let project = fresh!("submodule")?;
    fs::write(project.join(".git"), "gitdir: ../.git/modules/library\n")?;
    let created = create(&project)?;
    assert_eq!(find(&project)?, created);
    Ok(())
}

#[test]
fn init_inside_a_worktree_is_refused_and_names_the_main_checkout() -> Result<(), Box<dyn Error>> {
    let root = fresh!("refused")?;
    let main = root.join("main");
    checkout(&main, "side", "../main/.git/worktrees/side")?;
    let failure = create(&root.join("side"))
        .err()
        .ok_or("a store was created in a worktree")?;
    assert_eq!(failure.code, Code::Refused);
    assert!(
        failure
            .message
            .ends_with(&format!("run hypha init in {}", main.display()))
    );
    assert!(!root.join("side").join(FOLDER).exists());
    Ok(())
}

#[test]
fn init_in_a_folder_inside_a_worktree_is_refused_and_names_the_main_checkout() -> Result<(), Box<dyn Error>> {
    let root = fresh!("inside")?;
    let main = root.join("main");
    checkout(&main, "side", "../main/.git/worktrees/side")?;
    let inner = root.join("side").join("topic").join("subtopic");
    fs::create_dir_all(&inner)?;
    let failure = create(&inner).err().ok_or("a store was created inside a worktree")?;
    assert_eq!(failure.code, Code::Refused);
    assert_eq!(
        failure.message,
        format!(
            "{} is a git worktree, whose agents share the store of the main checkout: run hypha init in {}",
            root.join("side").display(),
            main.display()
        )
    );
    assert!(!inner.join(FOLDER).exists());
    Ok(())
}

#[test]
fn init_below_a_project_is_refused_and_names_the_project() -> Result<(), Box<dyn Error>> {
    let project = fresh!("nested")?;
    create(&project)?;
    let below = project.join("topic").join("subtopic");
    fs::create_dir_all(&below)?;
    let failure = create(&below)
        .err()
        .ok_or("a second store was created below the project")?;
    assert_eq!(failure.code, Code::Exists);
    assert_eq!(
        failure.message,
        format!(
            "{} already holds a project: open it in the view, or run hypha status there",
            project.display()
        )
    );
    assert!(!below.join(FOLDER).exists());
    Ok(())
}

#[test]
fn the_bundled_sqlite_is_new_enough() {
    assert!(sqlite() >= LEAST_SQLITE);
}
