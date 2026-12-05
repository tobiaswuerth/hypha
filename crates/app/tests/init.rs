use std::error::Error;
use std::fs;
use std::path::{Path, PathBuf};

use hypha_app::{Arguments, BRIEFED, CLI_LEASE_SECONDS, Call, INIT, INSTRUCTIONS, SETUP, Setting, perform};
use hypha_domain::answers::Code;
use hypha_domain::health::dotted;
use hypha_store::sqlite;
use hypha_testkit::fresh;

fn setting(name: &str) -> Result<Setting, Box<dyn Error>> {
    Ok(Setting {
        directory: fresh!(name)?,
        agent: Some("a".to_owned()),
        role: None,
        lease: CLI_LEASE_SECONDS,
        run_end: None,
        home: PathBuf::new(),
    })
}

fn init(setting: &Setting) -> Result<String, Box<dyn Error>> {
    Ok(perform(
        &INIT,
        &Call::new(setting.clone(), 10, 7, Arguments::default()),
    )?)
}

fn written(folder: &Path) -> Result<Vec<String>, Box<dyn Error>> {
    let mut names: Vec<String> = fs::read_dir(folder)?
        .map(|entry| entry.map(|entry| entry.file_name().to_string_lossy().into_owned()))
        .collect::<Result<_, _>>()?;
    names.sort();
    Ok(names)
}

#[test]
fn init_names_the_project_and_its_store_and_says_how_to_put_an_agent_to_work() -> Result<(), Box<dyn Error>> {
    let setting = setting("init")?;
    let answer = init(&setting)?;
    let store = setting.directory.join(".hypha").join("store.db");
    let head = format!(
        "created the project in {}\nSTORE      {} (SQLite {})\n\n{SETUP}",
        setting.directory.display(),
        store.display(),
        dotted(sqlite())
    );
    assert_eq!(answer, head);
    assert!(SETUP.contains("\n  hypha serve\n"));
    assert!(SETUP.contains("\n  hypha add goal \"<the target>\" --criterion \"<how to tell that it is reached>\""));
    assert!(SETUP.contains("\n  hypha drive --command \"<your agent's command> {brief}\" --start\n"));
    assert_eq!(written(&setting.directory)?, [".hypha"]);
    Ok(())
}

#[test]
fn init_leaves_the_instructions_a_project_gives_its_agents_as_they_are() -> Result<(), Box<dyn Error>> {
    let setting = setting("beside")?;
    fs::write(setting.directory.join("AGENTS.md"), "# Rules\n")?;
    init(&setting)?;
    assert_eq!(fs::read_to_string(setting.directory.join("AGENTS.md"))?, "# Rules\n");
    assert_eq!(written(&setting.directory)?, [".hypha", "AGENTS.md"]);
    Ok(())
}

#[test]
fn the_instructions_of_the_server_send_an_agent_without_a_brief_through_the_steps_of_one_that_drives_itself() {
    assert!(INSTRUCTIONS.starts_with("Hypha holds this project's tasks and knowledge"));
    assert!(INSTRUCTIONS.contains("call orient first, claim with next before you work"));
    assert!(INSTRUCTIONS.contains("finish with conclude and at least one finding"));
}

#[test]
fn the_words_for_a_briefed_agent_send_it_to_its_brief_and_name_its_tools() {
    assert!(BRIEFED.contains("Your brief says what to do and how to end: follow it."));
    assert!(BRIEFED.ends_with("These tools are all your role may call."));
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
