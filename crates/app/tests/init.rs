use std::error::Error;
use std::fs;

use hypha_app::{Arguments, CLI_LEASE_SECONDS, Call, INIT, INSTRUCTIONS, SETUP, Setting, perform};
use hypha_domain::answers::Code;
use hypha_domain::health::dotted;
use hypha_domain::setup::{MCP_JSON, section};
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
fn init_names_the_project_and_store_writes_the_agents_files_and_says_how_to_start_agents() -> Result<(), Box<dyn Error>>
{
    let setting = setting("init")?;
    let answer = init(&setting)?;
    let store = setting.directory.join(".hypha").join("store.db");
    let head = format!(
        "created the project in {}\nSTORE      {} (SQLite {})\nAGENTS.md  created with the Hypha section every \
         agent reads\n.mcp.json  created: Claude Code starts hypha mcp from it, after asking you once\n\n{SETUP}",
        setting.directory.display(),
        store.display(),
        dotted(sqlite())
    );
    assert_eq!(answer, head);
    assert!(SETUP.contains("\n  command  hypha\n  args     mcp\n  env      HYPHA_AGENT=<the agent's name>\n"));
    assert!(INSTRUCTIONS.starts_with("Hypha holds this project's tasks and knowledge"));
    assert_eq!(
        fs::read_to_string(setting.directory.join("AGENTS.md"))?,
        section(INSTRUCTIONS)
    );
    assert_eq!(fs::read_to_string(setting.directory.join(".mcp.json"))?, MCP_JSON);
    Ok(())
}

#[test]
fn init_adds_its_section_beside_what_is_there_and_keeps_an_mcp_file() -> Result<(), Box<dyn Error>> {
    let setting = setting("beside")?;
    fs::write(setting.directory.join("AGENTS.md"), "# Rules\n")?;
    fs::write(setting.directory.join(".mcp.json"), "{}\n")?;
    fs::write(setting.directory.join("CLAUDE.md"), "# Claude\n")?;
    let answer = init(&setting)?;
    assert!(answer.contains("\nAGENTS.md  gained the Hypha section every agent reads; the rest is as it was\n"));
    assert!(answer.contains("\n.mcp.json  kept as it was: add Hypha's MCP server to it as below\n"));
    assert!(answer.contains("\nCLAUDE.md  does not name AGENTS.md, so Claude Code reads CLAUDE.md alone"));
    assert_eq!(
        fs::read_to_string(setting.directory.join("AGENTS.md"))?,
        format!("# Rules\n\n{}", section(INSTRUCTIONS))
    );
    assert_eq!(fs::read_to_string(setting.directory.join(".mcp.json"))?, "{}\n");
    Ok(())
}

#[test]
fn init_keeps_an_agents_file_that_has_its_section_already() -> Result<(), Box<dyn Error>> {
    let setting = setting("kept")?;
    let file = format!("# Rules\n\n{}", section("an older procedure"));
    fs::write(setting.directory.join("AGENTS.md"), &file)?;
    let answer = init(&setting)?;
    assert!(answer.contains("\nAGENTS.md  has the Hypha section already\n"));
    assert!(answer.contains("\n.mcp.json  created: Claude Code starts hypha mcp from it"));
    assert!(!answer.contains("CLAUDE.md"));
    assert_eq!(fs::read_to_string(setting.directory.join("AGENTS.md"))?, file);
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
