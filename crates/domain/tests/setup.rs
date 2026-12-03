use hypha_domain::setup::{AGENTS, CLAUDE, END, MCP, MCP_JSON, START, Written, agents_file, linked, report, section};

const STEPS: &str = "Hypha holds this project's tasks.\n1. Call orient first.";

#[test]
fn a_new_agents_file_holds_the_hypha_section_alone() {
    let expected = format!("{START}\n## Hypha\n\n{STEPS}\n{END}\n");
    assert_eq!(section(STEPS), expected);
    assert_eq!(agents_file(None, STEPS), Some(expected));
}

#[test]
fn an_agents_file_keeps_its_text_and_gains_the_section_once() {
    assert_eq!(
        agents_file(Some("# Rules\n\nBe kind.\n"), STEPS),
        Some(format!("# Rules\n\nBe kind.\n\n{}", section(STEPS)))
    );
    assert_eq!(
        agents_file(Some("# Rules"), STEPS),
        Some(format!("# Rules\n\n{}", section(STEPS)))
    );
    let again = format!("# Rules\n\n{}", section(STEPS));
    assert_eq!(agents_file(Some(&again), STEPS), None);
}

#[test]
fn the_mcp_file_starts_the_server_under_the_name_the_agent_was_started_with() {
    assert_eq!((AGENTS, MCP, CLAUDE), ("AGENTS.md", ".mcp.json", "CLAUDE.md"));
    assert_eq!(
        MCP_JSON,
        "{\n  \"mcpServers\": {\n    \"hypha\": {\n      \"command\": \"hypha\",\n      \"args\": [\"mcp\"],\n      \
         \"env\": { \"HYPHA_AGENT\": \"${HYPHA_AGENT:-}\" }\n    }\n  }\n}\n"
    );
}

#[test]
fn claude_reads_the_agents_file_when_it_has_no_file_of_its_own_or_names_it() {
    assert!(linked(None));
    assert!(linked(Some("Read @AGENTS.md first.")));
    assert!(!linked(Some("# Claude's rules")));
}

#[test]
fn the_report_says_what_init_wrote_and_what_it_kept() {
    assert_eq!(
        report(Written::Created, Written::Created, true),
        "AGENTS.md  created with the Hypha section every agent reads\n.mcp.json  created: Claude Code starts hypha \
         mcp from it, after asking you once\n"
    );
    assert_eq!(
        report(Written::Appended, Written::Kept, false),
        "AGENTS.md  gained the Hypha section every agent reads; the rest is as it was\n.mcp.json  kept as it was: \
         add Hypha's MCP server to it as below\nCLAUDE.md  does not name AGENTS.md, so Claude Code reads CLAUDE.md \
         alone: add the line @AGENTS.md to it\n"
    );
    assert!(report(Written::Kept, Written::Created, true).starts_with("AGENTS.md  has the Hypha section already\n"));
}
