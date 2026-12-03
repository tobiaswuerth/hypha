mod command;
mod reading;

use core::fmt::Display;

use clap::ArgMatches;
use hypha_app::{Arguments, SERVE, VERBS, Verb, WORK};
use hypha_domain::answers::{Code, Failure};

pub use command::{COMMAND, EVERY, NAMED, PORT, TASK, command};
pub use reading::arguments;

pub const NAME: &str = "hypha";
pub const ABOUT: &str = "A shared graph of tasks and knowledge for agents";
pub const SERVING: &str = "Serve the agents' tools over stdio, as an MCP server";
pub const HOSTING: &str = "Serve the view of your projects in the browser, on this machine only, and start their agents, a fresh one for \
     each job";
pub const WORKING: &str =
    "Give a fresh agent one job, with the role the project needs next, and settle it when its command ends";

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
    pub every: u64,
}

#[derive(Debug, Clone)]
pub enum Invocation {
    Run(&'static Verb, Arguments),
    Mcp,
    Host(Hosting),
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
    if name == SERVE {
        return Invocation::Host(Hosting {
            port: chosen.get_one::<u16>(PORT).copied().unwrap_or_default(),
            every: chosen.get_one::<u64>(EVERY).copied().unwrap_or_default(),
        });
    }
    if name == WORK {
        let command = chosen
            .get_many::<String>(COMMAND)
            .into_iter()
            .flatten()
            .cloned()
            .collect();
        let agent = chosen.get_one::<String>(NAMED).cloned().unwrap_or_default();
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
