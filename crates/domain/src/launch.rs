use crate::answers::{Code, Failure};
use crate::values::EVERYONE;

pub const MOST_NAME_CHARS: usize = 32;
pub const COMMAND: &str = "{command}";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Placeholders<'a> {
    pub name: &'a str,
    pub folder: &'a str,
    pub hypha: &'a str,
}

pub fn agent_name(name: &str) -> Result<(), Failure> {
    let length = name.chars().count();
    let plain = name
        .chars()
        .all(|character| character.is_ascii_alphanumeric() || character == '-' || character == '_');
    if (1..=MOST_NAME_CHARS).contains(&length) && plain && name != EVERYONE {
        return Ok(());
    }
    Err(Failure::new(
        Code::Argument,
        format!(
            "{name:?} cannot name an agent: use 1 to {MOST_NAME_CHARS} letters, digits, - or _, like a, b2 or \
             review-bot, and not {EVERYONE}"
        ),
    ))
}

pub fn agent_command(command: &[String]) -> Result<(), Failure> {
    if command.is_empty() {
        return Err(Failure::new(
            Code::Missing,
            "no command starts an agent: set HYPHA_COMMAND to the command that starts your agent's harness, then start \
             hypha web again",
        ));
    }
    Ok(())
}

#[must_use]
pub fn argv(template: &[String], command: &[String], values: &Placeholders<'_>) -> Vec<String> {
    let commands: Vec<String> = command.iter().map(|word| filled(word, values, "")).collect();
    let joined = commands.join(" ");
    template
        .iter()
        .flat_map(|word| {
            if word == COMMAND {
                commands.clone()
            } else {
                vec![filled(word, values, &joined)]
            }
        })
        .collect()
}

#[must_use]
pub fn launched(name: &str, command: &[String]) -> String {
    format!(
        "started {name} in a new terminal: it runs {} until hypha stop {name} ends it",
        command.join(" ")
    )
}

fn filled(word: &str, values: &Placeholders<'_>, command: &str) -> String {
    word.replace("{name}", values.name)
        .replace("{folder}", values.folder)
        .replace("{hypha}", values.hypha)
        .replace(COMMAND, command)
}
