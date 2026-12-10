use std::error::Error;
use std::fs;
use std::path::{Path, PathBuf};

use hypha_app::{Rounds, Setting, enlist, known, round};
use hypha_domain::kinds::Kind;
use hypha_domain::values::Node;
use hypha_store::MOST_STAGED;
use hypha_testkit::fresh;

use super::{Fleet, driven, task};
use crate::common::{NOW, project, seed};
use crate::twins::{twins, unlogged};

fn registry(name: &str) -> Result<PathBuf, Box<dyn Error>> {
    Ok(fresh!(name)?.join("projects.txt"))
}

fn rounds(registry: &Path) -> Rounds {
    Rounds {
        hypha: "/bin/hypha".to_owned(),
        registry: registry.to_path_buf(),
        last: std::collections::BTreeMap::new(),
        counted: std::collections::BTreeMap::new(),
    }
}

fn directory(setting: &Setting) -> String {
    setting.directory.display().to_string()
}

#[test]
fn a_round_reaps_once_and_drives_every_project_of_the_registry() -> Result<(), Box<dyn Error>> {
    let (first, second, off) = (project("round-first")?, project("round-second")?, project("round-off")?);
    for setting in [&first, &second] {
        task(setting, "t-0001")?;
        driven(setting, NOW, 1, 10)?;
    }
    task(&off, "t-0001")?;
    let list = registry("round-list")?;
    for setting in [&first, &second, &off] {
        enlist(&list, &setting.directory)?;
    }
    let mut fleet = Fleet::default();
    let mut state = rounds(&list);
    assert_eq!(
        round(&mut state, NOW + 1, &mut fleet),
        [
            format!("{}: started a1", directory(&first)),
            format!("{}: started a1", directory(&second))
        ]
    );
    assert_eq!((fleet.reaped, fleet.started.len()), (1, 2));
    Ok(())
}

#[test]
fn a_notice_is_said_once_until_it_changes() -> Result<(), Box<dyn Error>> {
    let setting = project("round-once")?;
    task(&setting, "t-0001")?;
    driven(&setting, NOW, 1, 10)?;
    let list = registry("round-once-list")?;
    enlist(&list, &setting.directory)?;
    let mut fleet = Fleet::default();
    let mut state = rounds(&list);
    assert_eq!(round(&mut state, NOW + 1, &mut fleet).len(), 1);
    assert_eq!(round(&mut state, NOW + 2, &mut fleet), Vec::<String>::new());
    assert_eq!(fleet.reaped, 2);
    Ok(())
}

#[test]
fn with_no_registry_yet_a_round_only_reaps() -> Result<(), Box<dyn Error>> {
    let list = registry("round-none")?;
    let mut fleet = Fleet::default();
    assert_eq!(round(&mut rounds(&list), NOW, &mut fleet), Vec::<String>::new());
    assert_eq!(fleet.reaped, 1);
    Ok(())
}

#[test]
fn a_registry_that_cannot_be_read_is_said_and_nothing_starts() -> Result<(), Box<dyn Error>> {
    let folder = fresh!("round-unreadable")?;
    let mut fleet = Fleet::default();
    let said = round(&mut rounds(&folder), NOW, &mut fleet);
    assert_eq!(said.len(), 1);
    assert!(said.first().is_some_and(|text| text.contains("[storage]")), "{said:?}");
    assert_eq!(fleet.started, Vec::<(Vec<String>, PathBuf)>::new());
    Ok(())
}

#[test]
fn a_project_that_fails_is_said_once_and_stays_on_the_list() -> Result<(), Box<dyn Error>> {
    let setting = project("round-broken")?;
    driven(&setting, NOW, 1, 10)?;
    let site = hypha_store::find(&setting.directory)?;
    fs::write(&site.store, b"not a database, and no more than a few bytes of it")?;
    let list = registry("round-broken-list")?;
    enlist(&list, &setting.directory)?;
    let mut state = rounds(&list);
    let said = round(&mut state, NOW, &mut Fleet::default());
    assert_eq!(said.len(), 1);
    assert!(
        said.first().is_some_and(|text| text.starts_with(&directory(&setting))),
        "{said:?}"
    );
    assert_eq!(round(&mut state, NOW + 1, &mut Fleet::default()), Vec::<String>::new());
    assert_eq!(known(&list)?, [setting.directory]);
    Ok(())
}

#[test]
fn a_project_whose_store_is_gone_is_taken_off_the_list() -> Result<(), Box<dyn Error>> {
    let kept = project("round-kept")?;
    let gone = fresh!("round-gone")?;
    let list = registry("round-gone-list")?;
    enlist(&list, &gone)?;
    enlist(&list, &kept.directory)?;
    let said = round(&mut rounds(&list), NOW, &mut Fleet::default());
    assert_eq!(said.len(), 1);
    let text = said.first().ok_or("nothing was said")?;
    assert!(text.starts_with(&gone.display().to_string()), "{text}");
    assert!(text.ends_with(": it is off the list of projects"), "{text}");
    assert_eq!(known(&list)?, [kept.directory]);
    Ok(())
}

#[test]
fn a_list_that_cannot_be_written_is_said_beside_the_missing_project() -> Result<(), Box<dyn Error>> {
    let gone = fresh!("round-stuck")?;
    let list = registry("round-stuck-list")?;
    enlist(&list, &gone)?;
    for number in 0..MOST_STAGED {
        fs::create_dir(list.with_extension(format!("hypha-new-{number}")))?;
    }
    let said = round(&mut rounds(&list), NOW, &mut Fleet::default());
    let text = said.first().ok_or("nothing was said")?;
    assert!(!text.ends_with("it is off the list of projects"), "{text}");
    assert!(text.contains("[storage]"), "{text}");
    assert_eq!(known(&list)?, [gone]);
    Ok(())
}

#[test]
fn a_round_counts_the_mess_of_a_project_again_only_when_its_graph_changed() -> Result<(), Box<dyn Error>> {
    let setting = project("round-counted")?;
    twins(&setting, 0..4)?;
    driven(&setting, NOW, 1, 10)?;
    let list = registry("round-counted-list")?;
    enlist(&list, &setting.directory)?;
    let mut fleet = Fleet::default();
    let mut state = rounds(&list);
    round(&mut state, NOW + 1, &mut fleet);
    assert_eq!(fleet.started.len(), 0);
    unlogged(&setting, 4..5)?;
    round(&mut state, NOW + 2, &mut fleet);
    assert_eq!(fleet.started.len(), 0, "the count of an unchanged graph is kept");
    seed(&setting, Node::new("f-9z", Kind::Finding, "Cells escape"), "c")?;
    round(&mut state, NOW + 3, &mut fleet);
    assert_eq!(fleet.started.len(), 1, "a change counts the graph afresh");
    Ok(())
}
