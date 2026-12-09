use crate::answers::{Code, Failure};
use crate::fields::BREAKS;
use crate::values::EVERYONE;

pub const ON: &str = "on";
pub const AGENTS: &str = "agents";
pub const RUNS: &str = "runs";
pub const SINCE: &str = "since";
pub const COMMAND: &str = "command";
pub const MODEL: &str = "model";
pub const SAID: &str = "said";
pub const SAID_AT: &str = "said_at";
pub const CHECK_SECONDS: &str = "check_seconds";
pub const USUAL_CHECK_SECONDS: usize = 120;
pub const MOST_CHECK_SECONDS: usize = 3_600;
pub const YES: &str = "1";
pub const NO: &str = "0";
pub const USUAL_AGENTS: usize = 1;
pub const USUAL_RUNS: usize = 30;
pub const MOST_AGENTS: usize = 16;
pub const MOST_RUNS: usize = 10_000;
pub const MOST_NAME_CHARS: usize = 32;
pub const MOST_COMMAND_CHARS: usize = 4_000;
pub const QUOTE: char = '"';

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Drive {
    pub on: bool,
    pub agents: usize,
    pub runs: usize,
    pub since: i64,
    pub command: String,
    pub model: String,
    pub said: String,
    pub said_at: i64,
    pub check_seconds: usize,
}

impl Default for Drive {
    fn default() -> Self {
        Self {
            on: false,
            agents: USUAL_AGENTS,
            runs: USUAL_RUNS,
            since: 0,
            command: String::new(),
            model: String::new(),
            said: String::new(),
            said_at: 0,
            check_seconds: USUAL_CHECK_SECONDS,
        }
    }
}

#[must_use]
pub fn drive(settings: &[(String, String)]) -> Drive {
    let usual = Drive::default();
    let text = |name: &str| {
        let found = settings.iter().find(|(known, _)| known == name);
        found.map_or("", |(_, value)| value.as_str())
    };
    Drive {
        on: text(ON) == YES,
        agents: text(AGENTS).parse().unwrap_or(usual.agents),
        runs: text(RUNS).parse().unwrap_or(usual.runs),
        since: text(SINCE).parse().unwrap_or(usual.since),
        command: text(COMMAND).to_owned(),
        model: text(MODEL).to_owned(),
        said: text(SAID).to_owned(),
        said_at: text(SAID_AT).parse().unwrap_or(usual.said_at),
        check_seconds: text(CHECK_SECONDS).parse().unwrap_or(usual.check_seconds),
    }
}

pub fn count(name: &str, given: i64, most: usize) -> Result<usize, Failure> {
    let counted = usize::try_from(given).ok().filter(|number| (1..=most).contains(number));
    counted.ok_or_else(|| {
        let message = format!("--{name} {given} is out of range: pass a whole number from 1 to {most}");
        Failure::new(Code::Argument, message)
    })
}

pub fn one_line(name: &str, value: &str) -> Result<(), Failure> {
    if value.contains(BREAKS) {
        return Err(Failure::new(
            Code::Argument,
            format!("--{name} is one line: write it as the command takes it"),
        ));
    }
    Ok(())
}

pub fn fits(command: &str) -> Result<(), Failure> {
    if command.contains(BREAKS) {
        return Err(Failure::new(
            Code::Argument,
            "the command is one line: join its words with spaces, or put them in a script that it runs",
        ));
    }
    if command.chars().filter(|character| *character == QUOTE).count() % 2 == 1 {
        return Err(Failure::new(
            Code::Argument,
            "the command opens a quote it does not close: close it with \", or leave the quote out",
        ));
    }
    let length = command.chars().count();
    if length <= MOST_COMMAND_CHARS {
        return Ok(());
    }
    Err(Failure::new(
        Code::Argument,
        format!(
            "the command is {length} characters long: keep it to at most {MOST_COMMAND_CHARS}, and put what does not \
             fit in a script that it runs"
        ),
    ))
}

#[must_use]
pub fn words(command: &str) -> Vec<String> {
    let mut found = Vec::new();
    let mut word = String::new();
    let mut begun = false;
    let mut quoted = false;
    for character in command.chars() {
        if character == QUOTE {
            quoted = !quoted;
            begun = true;
        } else if character.is_whitespace() && !quoted {
            if begun {
                found.push(core::mem::take(&mut word));
            }
            begun = false;
        } else {
            word.push(character);
            begun = true;
        }
    }
    if begun {
        found.push(word);
    }
    found
}

#[must_use]
pub fn plain_name(name: &str) -> bool {
    let length = name.chars().count();
    let plain = name
        .chars()
        .all(|character| character.is_ascii_alphanumeric() || character == '-' || character == '_');
    (1..=MOST_NAME_CHARS).contains(&length) && plain
}

pub fn agent_name(name: &str) -> Result<(), Failure> {
    if plain_name(name) && name != EVERYONE {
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

pub fn startable(drive: &Drive) -> Result<(), Failure> {
    if words(&drive.command).is_empty() {
        return Err(Failure::new(
            Code::Missing,
            "no command starts an agent yet: pass --command \"<the command that starts your agent for one job, with \
             {file} or {brief} in it>\"",
        ));
    }
    Ok(())
}
