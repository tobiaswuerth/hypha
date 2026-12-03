use std::error::Error;
use std::fs;

use hypha_app::{Arguments, CLI_LEASE_SECONDS, Call, INIT, INSTRUCTIONS, SETUP, Setting, perform};
use hypha_domain::answers::Code;
use hypha_domain::health::dotted;
use hypha_domain::setup::{HOOKS_JSON, MCP_JSON, section};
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
         agent reads\n.mcp.json  created: Claude Code starts hypha mcp from it, after asking you once\n\
         .claude/settings.json  created: Claude Code runs hypha orient as each session starts, and hypha guard \
         before each edit and stop\n\n{SETUP}",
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
    assert_eq!(
        fs::read_to_string(setting.directory.join(".claude").join("settings.json"))?,
        HOOKS_JSON
    );
    Ok(())
}

#[test]
fn init_adds_its_section_beside_what_is_there_and_keeps_an_mcp_file() -> Result<(), Box<dyn Error>> {
    let setting = setting("beside")?;
    fs::write(setting.directory.join("AGENTS.md"), "# Rules\n")?;
    fs::write(setting.directory.join(".mcp.json"), "{}\n")?;
    fs::write(setting.directory.join("CLAUDE.md"), "# Claude\n")?;
    fs::create_dir(setting.directory.join(".claude"))?;
    fs::write(setting.directory.join(".claude").join("settings.json"), "{}\n")?;
    let answer = init(&setting)?;
    assert!(answer.contains("\nAGENTS.md  gained the Hypha section every agent reads; the rest is as it was\n"));
    assert!(answer.contains("\n.mcp.json  kept as it was: add Hypha's MCP server to it as below\n"));
    assert!(answer.contains("\n.claude/settings.json  kept as it was: add Hypha's hooks to it as below\n"));
    assert!(answer.contains("\nCLAUDE.md  does not name AGENTS.md, so Claude Code reads CLAUDE.md alone"));
    assert!(answer.ends_with(&format!(
        "\nAdd these hooks to .claude/settings.json, so that Claude Code holds each named agent to its claim:\n\
         {HOOKS_JSON}"
    )));
    assert_eq!(
        fs::read_to_string(setting.directory.join("AGENTS.md"))?,
        format!("# Rules\n\n{}", section(INSTRUCTIONS))
    );
    assert_eq!(fs::read_to_string(setting.directory.join(".mcp.json"))?, "{}\n");
    assert_eq!(
        fs::read_to_string(setting.directory.join(".claude").join("settings.json"))?,
        "{}\n"
    );
    Ok(())
}

#[test]
fn init_keeps_an_agents_file_that_has_its_section_already() -> Result<(), Box<dyn Error>> {
    let setting = setting("kept")?;
    let file = format!("# Rules\n\n{}", section("an older procedure"));
    fs::write(setting.directory.join("AGENTS.md"), &file)?;
    fs::write(setting.directory.join(".mcp.json"), MCP_JSON)?;
    fs::create_dir(setting.directory.join(".claude"))?;
    fs::write(setting.directory.join(".claude").join("settings.json"), HOOKS_JSON)?;
    let answer = init(&setting)?;
    assert!(answer.contains("\nAGENTS.md  has the Hypha section already\n"));
    assert!(answer.contains("\n.mcp.json  names Hypha's server already\n"));
    assert!(answer.contains("\n.claude/settings.json  has Hypha's hooks already\n"));
    assert!(!answer.contains("CLAUDE.md"));
    assert!(answer.ends_with(SETUP));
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
