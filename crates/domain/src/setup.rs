pub const AGENTS: &str = "AGENTS.md";
pub const START: &str = "<!-- hypha:start -->";
pub const END: &str = "<!-- hypha:end -->";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Written {
    Created,
    Appended,
    Kept,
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
pub fn report(agents: Written) -> String {
    let said = match agents {
        Written::Created => "created with the Hypha section every agent reads",
        Written::Appended => "gained the Hypha section every agent reads; the rest is as it was",
        Written::Kept => "has the Hypha section already",
    };
    format!("{AGENTS}  {said}\n")
}
