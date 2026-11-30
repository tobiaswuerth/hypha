use core::fmt::Display;

use clap::Command;
use hypha_app::{VERBS, Verb};
use hypha_domain::answers::Failure;

pub const NAME: &str = "hypha";
pub const ABOUT: &str = "A shared graph of tasks and knowledge for agents";
pub const SERVE: &str = "mcp";
pub const SERVING: &str = "Serve the agents' tools over stdio, as an MCP server";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Message {
    pub text: String,
    pub failed: bool,
}

#[derive(Debug, Clone)]
pub enum Invocation {
    Run(&'static Verb),
    Serve,
    Say(Message),
}

#[must_use]
pub fn parse(arguments: &[String]) -> Invocation {
    match command().try_get_matches_from(arguments) {
        Ok(matches) => {
            let verb = VERBS.iter().find(|verb| matches.subcommand_name() == Some(verb.name));
            verb.map_or(Invocation::Serve, Invocation::Run)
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

fn command() -> Command {
    Command::new(NAME)
        .bin_name(NAME)
        .version(env!("CARGO_PKG_VERSION"))
        .about(ABOUT)
        .subcommand_required(true)
        .arg_required_else_help(true)
        .subcommands(VERBS.iter().map(|verb| Command::new(verb.name).about(verb.summary)))
        .subcommand(Command::new(SERVE).about(SERVING))
}
