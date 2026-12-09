use crate::answers::{Code, Failure};
use crate::drive::{
    AGENTS, CHECK_SECONDS, COMMAND, Drive, MODEL, MOST_AGENTS, MOST_CHECK_SECONDS, MOST_RUNS, RUNS, fits, words,
};
use crate::profiles::briefed;
use crate::render::lists::{number, one_line};

pub const FILE: &str = "drive.txt";
const COMMENT: char = '#';
const SEPARATOR: char = '=';
const BOM: char = '\u{feff}';
const MOST_SHOWN_CHARS: usize = 40;
const HEADER: [&str; 2] = [
    "# Your default scheduler setup: a project without a command of its own takes what it has not set.",
    "# hypha drive --save-default writes it from a project, hypha drive --use-default writes it into one.",
];

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Defaults {
    pub command: Option<String>,
    pub model: Option<String>,
    pub agents: Option<usize>,
    pub runs: Option<usize>,
    pub check_seconds: Option<usize>,
}

#[must_use]
pub fn kept(drive: &Drive) -> Defaults {
    Defaults {
        command: Some(drive.command.trim().to_owned()),
        model: Some(drive.model.trim().to_owned()),
        agents: Some(drive.agents),
        runs: Some(drive.runs),
        check_seconds: Some(drive.check_seconds),
    }
}

#[must_use]
pub fn assignments(defaults: &Defaults) -> Vec<(&'static str, String)> {
    let numbers = [
        (AGENTS, defaults.agents),
        (RUNS, defaults.runs),
        (CHECK_SECONDS, defaults.check_seconds),
    ];
    [(COMMAND, &defaults.command), (MODEL, &defaults.model)]
        .into_iter()
        .filter_map(|(key, value)| value.clone().map(|value| (key, value)))
        .chain(
            numbers
                .into_iter()
                .filter_map(|(key, value)| value.map(|value| (key, value.to_string()))),
        )
        .collect()
}

#[must_use]
pub fn missing(defaults: &Defaults, settings: &[(String, String)]) -> Defaults {
    let set = |key: &str| {
        settings
            .iter()
            .any(|(name, value)| name == key && !value.trim().is_empty())
    };
    if set(COMMAND) {
        return Defaults::default();
    }
    Defaults {
        command: defaults.command.clone(),
        model: defaults.model.clone().filter(|_| !set(MODEL)),
        agents: defaults.agents.filter(|_| !set(AGENTS)),
        runs: defaults.runs.filter(|_| !set(RUNS)),
        check_seconds: defaults.check_seconds.filter(|_| !set(CHECK_SECONDS)),
    }
}

#[must_use]
pub fn written(defaults: &Defaults) -> String {
    let lines = assignments(defaults)
        .into_iter()
        .map(|(key, value)| format!("{key} = {value}").trim_end().to_owned());
    HEADER
        .into_iter()
        .map(str::to_owned)
        .chain(lines)
        .collect::<Vec<_>>()
        .join("\n")
        + "\n"
}

#[must_use]
pub fn describe(defaults: &Defaults) -> String {
    let mut parts = Vec::new();
    if let Some(command) = &defaults.command {
        parts.push(format!("command {command}"));
    }
    if let Some(model) = &defaults.model {
        parts.push(if model.is_empty() {
            "no model".to_owned()
        } else {
            format!("model {model}")
        });
    }
    if let Some(agents) = defaults.agents {
        parts.push(format!("{} at once", number(agents, "agent", "agents")));
    }
    if let Some(runs) = defaults.runs {
        parts.push(format!("{runs} runs per start"));
    }
    if let Some(seconds) = defaults.check_seconds {
        parts.push(format!("checks of {seconds} s"));
    }
    if parts.is_empty() {
        return "nothing".to_owned();
    }
    parts.join(", ")
}

fn shown(text: &str) -> String {
    one_line(text, MOST_SHOWN_CHARS)
}

fn refused(line: usize, problem: &str, fix: &str) -> Failure {
    Failure::new(Code::Argument, format!("{FILE} line {line}: {problem}: {fix}"))
}

fn counted(line: usize, key: &str, value: &str, most: usize) -> Result<usize, Failure> {
    let count = value.parse::<usize>().ok().filter(|count| (1..=most).contains(count));
    count.ok_or_else(|| {
        refused(
            line,
            &format!("{key} = {} is not allowed", shown(value)),
            &format!("write a whole number from 1 to {most}"),
        )
    })
}

fn taken(defaults: &Defaults, key: &str) -> bool {
    assignments(defaults).iter().any(|(name, _)| *name == key)
}

fn setting(defaults: &mut Defaults, line: usize, text: &str) -> Result<(), Failure> {
    let Some((key, value)) = text.split_once(SEPARATOR) else {
        return Err(refused(
            line,
            &format!("{:?} sets nothing", shown(text)),
            "write key = value, like agents = 2",
        ));
    };
    let (key, value) = (key.trim(), value.trim());
    if taken(defaults, key) {
        return Err(refused(line, &format!("{key} is there twice"), "remove one of them"));
    }
    match key {
        COMMAND => {
            fits(value)
                .and_then(|()| briefed(&words(value)))
                .map_err(|failure| refused(line, &failure.message, "fix the command"))?;
            defaults.command = Some(value.to_owned());
        }
        MODEL => defaults.model = Some(value.to_owned()),
        AGENTS => defaults.agents = Some(counted(line, key, value, MOST_AGENTS)?),
        RUNS => defaults.runs = Some(counted(line, key, value, MOST_RUNS)?),
        CHECK_SECONDS => defaults.check_seconds = Some(counted(line, key, value, MOST_CHECK_SECONDS)?),
        _ => {
            return Err(refused(
                line,
                &format!("{:?} is no setting", shown(key)),
                "use command, model, agents, runs or check_seconds",
            ));
        }
    }
    Ok(())
}

pub fn parse(text: &str) -> Result<Defaults, Failure> {
    let mut defaults = Defaults::default();
    let text = text.strip_prefix(BOM).unwrap_or(text);
    for (at, raw) in text.lines().enumerate() {
        let line = raw.trim();
        if !line.is_empty() && !line.starts_with(COMMENT) {
            setting(&mut defaults, at + 1, line)?;
        }
    }
    Ok(defaults)
}
