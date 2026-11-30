use std::collections::BTreeSet;
use std::error::Error;

use hypha_app::{Setting, VERBS, init, orient};
use hypha_domain::answers::Code;
use hypha_domain::health::dotted;
use hypha_store::sqlite;
use hypha_testkit::fresh;

const BASE: &str = env!("CARGO_TARGET_TMPDIR");

fn setting(name: &str) -> Result<Setting, Box<dyn Error>> {
    Ok(Setting {
        directory: fresh(BASE, name)?,
        agent: Some("a".to_owned()),
        synced: Vec::new(),
    })
}

#[test]
fn init_briefs_on_the_project_it_created() -> Result<(), Box<dyn Error>> {
    let setting = setting("init")?;
    let briefing = init(&setting)?;
    assert_eq!(briefing.project, setting.directory.display().to_string());
    assert_eq!(briefing.agent, setting.agent);
    assert_eq!(briefing.sqlite, dotted(sqlite()));
    assert_eq!(briefing.concerns, Vec::<String>::new());
    Ok(())
}

#[test]
fn orient_briefs_as_init_did() -> Result<(), Box<dyn Error>> {
    let setting = setting("orient")?;
    let created = init(&setting)?;
    assert_eq!(orient(&setting)?, created);
    Ok(())
}

#[test]
fn orient_fails_where_no_project_is() -> Result<(), Box<dyn Error>> {
    let failure = orient(&setting("nothing")?).err().ok_or("oriented without a project")?;
    assert_eq!(failure.code, Code::Missing);
    Ok(())
}

#[test]
fn a_project_in_a_synced_folder_raises_a_concern() -> Result<(), Box<dyn Error>> {
    let setting = Setting {
        synced: vec![BASE.to_owned()],
        ..setting("synced")?
    };
    assert_eq!(init(&setting)?.concerns.len(), 1);
    Ok(())
}

#[test]
fn the_table_runs_each_verb_under_a_name_of_its_own() -> Result<(), Box<dyn Error>> {
    let setting = setting("table")?;
    let briefings = VERBS
        .iter()
        .map(|verb| (verb.run)(&setting))
        .collect::<Result<Vec<_>, _>>()?;
    assert_eq!(briefings.len(), VERBS.len());
    assert_eq!(
        VERBS.iter().map(|verb| verb.name).collect::<BTreeSet<_>>().len(),
        VERBS.len()
    );
    Ok(())
}
