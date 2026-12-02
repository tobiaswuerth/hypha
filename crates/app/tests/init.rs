use std::error::Error;

use hypha_app::{Arguments, CLI_LEASE_SECONDS, Call, INIT, INSTRUCTIONS, SETUP, Setting, perform};
use hypha_domain::answers::Code;
use hypha_domain::health::dotted;
use hypha_store::sqlite;
use hypha_testkit::fresh;

fn setting(name: &str) -> Result<Setting, Box<dyn Error>> {
    Ok(Setting {
        directory: fresh!(name)?,
        agent: Some("a".to_owned()),
        lease: CLI_LEASE_SECONDS,
    })
}

fn init(setting: &Setting) -> Result<String, Box<dyn Error>> {
    Ok(perform(
        &INIT,
        &Call::new(setting.clone(), 10, 7, Arguments::default()),
    )?)
}

#[test]
fn init_names_the_project_and_store_and_says_how_to_set_up_the_agents() -> Result<(), Box<dyn Error>> {
    let setting = setting("init")?;
    let answer = init(&setting)?;
    let store = setting.directory.join(".hypha").join("store.db");
    let head = format!(
        "created the project in {}\nSTORE      {} (SQLite {})\n\n{SETUP}\n  {INSTRUCTIONS}\n",
        setting.directory.display(),
        store.display(),
        dotted(sqlite())
    );
    assert_eq!(answer, head);
    assert!(SETUP.contains("\n  command  hypha\n  args     mcp\n  env      HYPHA_AGENT=<the agent's name>\n"));
    assert!(INSTRUCTIONS.starts_with("Hypha holds this project's tasks and knowledge"));
    Ok(())
}

#[test]
fn init_refuses_a_folder_that_holds_a_project() -> Result<(), Box<dyn Error>> {
    let setting = setting("twice")?;
    init(&setting)?;
    let failure = perform(&INIT, &Call::new(setting, 10, 7, Arguments::default()))
        .err()
        .ok_or("created twice")?;
    assert_eq!(failure.code, Code::Exists);
    Ok(())
}
