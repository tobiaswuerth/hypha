mod command;
mod reading;

use core::fmt::Display;

use clap::ArgMatches;
use hypha_app::{Arguments, RUN, SERVE, VERBS, Verb, WEB, WORK};
use hypha_domain::answers::{Code, Failure};

pub use command::{COMMAND, EVERY, NAMED, PORT, RUNS, TASK, WORKERS, command};
pub use reading::arguments;

pub const NAME: &str = "hypha";
pub const ABOUT: &str = "A shared graph of tasks and knowledge for agents";
pub const SERVING: &str = "Serve the agents' tools over stdio, as an MCP server";
pub const VIEWING: &str = "Serve a live view of your projects in the browser, on this machine only";
pub const HOSTING: &str = "Serve the view and, given a command, start a fresh agent for each job of this project";
pub const RUNNING: &str = "Run a command as a named agent in this terminal, until it ends or hypha stop ends it";
pub const WORKING: &str =
    "Give a fresh agent one job, a ready task or the planning, and settle it when its command ends";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Exit {
    Answered,
    Failed,
    Refused,
}

impl Exit {
    #[must_use]
    pub const fn code(self) -> u8 {
        match self {
            Self::Answered => 0,
            Self::Failed => 1,
            Self::Refused => 2,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Message {
    pub text: String,
    pub exit: Exit,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Hosting {
    pub port: u16,
    pub workers: u64,
    pub runs: u64,
    pub every: u64,
    pub command: Vec<String>,
}

#[derive(Debug, Clone)]
pub enum Invocation {
    Run(&'static Verb, Arguments),
    Mcp,
    Web(u16),
    Host(Hosting),
    Supervise(String, Vec<String>),
    Work(String, Option<String>, Vec<String>),
    Say(Message),
}

#[must_use]
pub fn parse(arguments: &[String]) -> Invocation {
    parse_with(&VERBS, arguments)
}

#[must_use]
pub fn parse_with(verbs: &'static [Verb], line: &[String]) -> Invocation {
    match command(verbs).try_get_matches_from(line) {
        Ok(matches) => {
            let chosen = matches
                .subcommand()
                .map(|(name, chosen)| invocation(verbs, name, chosen));
            chosen.unwrap_or(Invocation::Mcp)
        }
        Err(error) => Invocation::Say(Message {
            text: error.to_string(),
            exit: if error.use_stderr() {
                Exit::Failed
            } else {
                Exit::Answered
            },
        }),
    }
}

fn invocation(verbs: &'static [Verb], name: &str, chosen: &ArgMatches) -> Invocation {
    if name == WEB {
        return Invocation::Web(chosen.get_one::<u16>(PORT).copied().unwrap_or_default());
    }
    let command = chosen
        .try_get_many::<String>(COMMAND)
        .ok()
        .flatten()
        .into_iter()
        .flatten()
        .cloned()
        .collect();
    if name == SERVE {
        let number = |name: &str| chosen.get_one::<u64>(name).copied().unwrap_or_default();
        return Invocation::Host(Hosting {
            port: chosen.get_one::<u16>(PORT).copied().unwrap_or_default(),
            workers: number(WORKERS),
            runs: number(RUNS),
            every: number(EVERY),
            command,
        });
    }
    if name == RUN || name == WORK {
        let agent = chosen.get_one::<String>(NAMED).cloned().unwrap_or_default();
        if name == RUN {
            return Invocation::Supervise(agent, command);
        }
        let task = chosen.get_one::<String>(TASK).cloned();
        return Invocation::Work(agent, task, command);
    }
    let verb = verbs.iter().find(|verb| verb.name == name);
    verb.map_or(Invocation::Mcp, |verb| Invocation::Run(verb, arguments(verb, chosen)))
}

#[must_use]
pub fn answer<Answer: Display>(outcome: Result<Answer, Failure>) -> Message {
    match outcome {
        Ok(answer) => Message {
            text: answer.to_string(),
            exit: Exit::Answered,
        },
        Err(failure) => Message {
            text: format!("error: {failure}\n"),
            exit: if failure.code == Code::Refused {
                Exit::Refused
            } else {
                Exit::Failed
            },
        },
    }
}
