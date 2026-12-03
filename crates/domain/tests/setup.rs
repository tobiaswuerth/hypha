use hypha_domain::setup::{
    AGENTS, CLAUDE, CLAUDE_FOLDER, END, HOOKS_JSON, HOOKS_MARK, MCP, MCP_JSON, MCP_MARK, SETTINGS, START, Setup,
    Written, advice, agents_file, linked, report, section, written,
};

const STEPS: &str = "Hypha holds this project's tasks.\n1. Call orient first.";

const CREATED: Setup = Setup {
    agents: Written::Created,
    mcp: Written::Created,
    hooks: Written::Created,
    claude_reads_agents: true,
};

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
fn the_hooks_orient_each_session_and_guard_each_edit_and_stop() {
    assert_eq!((CLAUDE_FOLDER, SETTINGS), (".claude", "settings.json"));
    assert_eq!(
        HOOKS_JSON,
        "{\n  \"hooks\": {\n    \"SessionStart\": [\n      { \"hooks\": [{ \"type\": \"command\", \"command\": \"hypha \
         orient\" }] }\n    ],\n    \"PreToolUse\": [\n      {\n        \"matcher\": \
         \"Edit|Write|MultiEdit|NotebookEdit\",\n        \"hooks\": [{ \"type\": \"command\", \"command\": \"hypha \
         guard\" }]\n      }\n    ],\n    \"Stop\": [\n      { \"hooks\": [{ \"type\": \"command\", \"command\": \
         \"hypha guard --stop\" }] }\n    ]\n  }\n}\n"
    );
}

#[test]
fn a_file_init_does_not_edit_is_created_or_kept_and_found_with_or_without_hypha() {
    assert_eq!(written(None, HOOKS_MARK), Written::Created);
    assert_eq!(written(Some(HOOKS_JSON), HOOKS_MARK), Written::Kept);
    assert_eq!(written(Some(MCP_JSON), MCP_MARK), Written::Kept);
    assert_eq!(written(Some("{}\n"), HOOKS_MARK), Written::Lacking);
    assert_eq!(written(Some("{}\n"), MCP_MARK), Written::Lacking);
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
        report(&CREATED),
        "AGENTS.md  created with the Hypha section every agent reads\n.mcp.json  created: Claude Code starts hypha \
         mcp from it, after asking you once\n.claude/settings.json  created: Claude Code runs hypha orient as each \
         session starts, and hypha guard before each edit and stop\n"
    );
    let kept = Setup {
        agents: Written::Kept,
        mcp: Written::Kept,
        hooks: Written::Kept,
        claude_reads_agents: true,
    };
    assert_eq!(
        report(&kept),
        "AGENTS.md  has the Hypha section already\n.mcp.json  names Hypha's server already\n.claude/settings.json  \
         has Hypha's hooks already\n"
    );
    let lacking = Setup {
        agents: Written::Appended,
        mcp: Written::Lacking,
        hooks: Written::Lacking,
        claude_reads_agents: false,
    };
    assert_eq!(
        report(&lacking),
        "AGENTS.md  gained the Hypha section every agent reads; the rest is as it was\n.mcp.json  kept as it was: \
         add Hypha's MCP server to it as below\n.claude/settings.json  kept as it was: add Hypha's hooks to it as \
         below\nCLAUDE.md  does not name AGENTS.md, so Claude Code reads CLAUDE.md alone: add the line @AGENTS.md to \
         it\n"
    );
}

#[test]
fn the_hooks_are_shown_only_when_the_settings_lack_them() {
    assert_eq!(advice(&CREATED), "");
    let lacking = Setup {
        hooks: Written::Lacking,
        ..CREATED
    };
    assert_eq!(
        advice(&lacking),
        format!(
            "\nAdd these hooks to .claude/settings.json, so that Claude Code holds each named agent to its claim:\n\
             {HOOKS_JSON}"
        )
    );
}
