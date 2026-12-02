mod command;
mod reading;

use core::fmt::Display;

use hypha_app::{Arguments, VERBS, Verb};
use hypha_domain::answers::Failure;

pub use command::command;
pub use reading::arguments;

pub const NAME: &str = "hypha";
pub const ABOUT: &str = "A shared graph of tasks and knowledge for agents";
pub const SERVING: &str = "Serve the agents' tools over stdio, as an MCP server";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Message {
    pub text: String,
    pub failed: bool,
}

#[derive(Debug, Clone)]
pub enum Invocation {
    Run(&'static Verb, Arguments),
    Serve,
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
            let chosen = matches.subcommand().and_then(|(name, chosen)| {
                let verb = verbs.iter().find(|verb| verb.name == name)?;
                Some(Invocation::Run(verb, arguments(verb, chosen)))
            });
            chosen.unwrap_or(Invocation::Serve)
        }
        Err(error) => Invocation::Say(Message {
            text: error.to_string(),
            failed: error.use_stderr(),
        }),
    }
}

#[must_use]
pub fn answer<Answer: Display>(outcome: Result<Answer, Failure>) -> Message {
    match outcome {
        Ok(answer) => Message {
            text: answer.to_string(),
            failed: false,
        },
        Err(failure) => Message {
            text: format!("error: {failure}\n"),
            failed: true,
        },
    }
}
