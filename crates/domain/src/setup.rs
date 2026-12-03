pub const AGENTS: &str = "AGENTS.md";
pub const MCP: &str = ".mcp.json";
pub const CLAUDE: &str = "CLAUDE.md";
pub const CLAUDE_FOLDER: &str = ".claude";
pub const SETTINGS: &str = "settings.json";
pub const START: &str = "<!-- hypha:start -->";
pub const END: &str = "<!-- hypha:end -->";
pub const MCP_MARK: &str = "\"hypha\"";
pub const HOOKS_MARK: &str = "hypha guard";
pub const MCP_JSON: &str = "{\n  \"mcpServers\": {\n    \"hypha\": {\n      \"command\": \"hypha\",\n      \"args\": \
                            [\"mcp\"],\n      \"env\": { \"HYPHA_AGENT\": \"${HYPHA_AGENT:-}\" }\n    }\n  }\n}\n";
pub const HOOKS_JSON: &str = "{\n  \"hooks\": {\n    \"SessionStart\": [\n      { \"hooks\": [{ \"type\": \"command\", \
                              \"command\": \"hypha orient\" }] }\n    ],\n    \"PreToolUse\": [\n      {\n        \
                              \"matcher\": \"Edit|Write|MultiEdit|NotebookEdit\",\n        \"hooks\": [{ \"type\": \
                              \"command\", \"command\": \"hypha guard\" }]\n      }\n    ],\n    \"Stop\": [\n      { \
                              \"hooks\": [{ \"type\": \"command\", \"command\": \"hypha guard --stop\" }] }\n    ]\n  \
                              }\n}\n";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Written {
    Created,
    Appended,
    Kept,
    Lacking,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Setup {
    pub agents: Written,
    pub mcp: Written,
    pub hooks: Written,
    pub claude_reads_agents: bool,
}

#[must_use]
pub fn section(instructions: &str) -> String {
    format!("{START}\n## Hypha\n\n{instructions}\n{END}\n")
}

#[must_use]
pub fn agents_file(existing: Option<&str>, instructions: &str) -> Option<String> {
    match existing {
        Some(text) if text.contains(START) => None,
        Some(text) => {
            let gap = if text.ends_with('\n') { "\n" } else { "\n\n" };
            Some(format!("{text}{gap}{}", section(instructions)))
        }
        None => Some(section(instructions)),
    }
}

#[must_use]
pub fn written(existing: Option<&str>, mark: &str) -> Written {
    match existing {
        None => Written::Created,
        Some(text) if text.contains(mark) => Written::Kept,
        Some(_) => Written::Lacking,
    }
}

#[must_use]
pub fn linked(claude: Option<&str>) -> bool {
    claude.is_none_or(|text| text.contains(AGENTS))
}

#[must_use]
pub fn report(setup: &Setup) -> String {
    let agents = match setup.agents {
        Written::Created => "created with the Hypha section every agent reads",
        Written::Appended => "gained the Hypha section every agent reads; the rest is as it was",
        Written::Kept | Written::Lacking => "has the Hypha section already",
    };
    let mcp = match setup.mcp {
        Written::Created => "created: Claude Code starts hypha mcp from it, after asking you once",
        Written::Kept => "names Hypha's server already",
        Written::Appended | Written::Lacking => "kept as it was: add Hypha's MCP server to it as below",
    };
    let hooks = match setup.hooks {
        Written::Created => {
            "created: Claude Code runs hypha orient as each session starts, and hypha guard before each edit and stop"
        }
        Written::Kept => "has Hypha's hooks already",
        Written::Appended | Written::Lacking => "kept as it was: add Hypha's hooks to it as below",
    };
    let mut lines = vec![
        format!("{AGENTS}  {agents}"),
        format!("{MCP}  {mcp}"),
        format!("{CLAUDE_FOLDER}/{SETTINGS}  {hooks}"),
    ];
    if !setup.claude_reads_agents {
        lines.push(format!(
            "{CLAUDE}  does not name {AGENTS}, so Claude Code reads {CLAUDE} alone: add the line @{AGENTS} to it"
        ));
    }
    lines.join("\n") + "\n"
}

#[must_use]
pub fn advice(setup: &Setup) -> String {
    match setup.hooks {
        Written::Appended | Written::Lacking => format!(
            "\nAdd these hooks to {CLAUDE_FOLDER}/{SETTINGS}, so that Claude Code holds each named agent to its \
             claim:\n{HOOKS_JSON}"
        ),
        Written::Created | Written::Kept => String::new(),
    }
}
