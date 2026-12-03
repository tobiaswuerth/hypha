use clap::builder::PossibleValuesParser;
use clap::{Arg, ArgAction, Command, value_parser};
use hypha_app::{Form, MCP, Parameter, RUN, SERVE, Verb, WEB, WORK};

use crate::{ABOUT, HOSTING, NAME, RUNNING, SERVING, VIEWING, WORKING};

pub const PORT: &str = "port";
pub const NAMED: &str = "name";
pub const COMMAND: &str = "command";
pub const TASK: &str = "task";
pub const WORKERS: &str = "workers";
pub const RUNS: &str = "runs";
pub const EVERY: &str = "every";

#[must_use]
pub fn command(verbs: &'static [Verb]) -> Command {
    Command::new(NAME)
        .bin_name(NAME)
        .version(env!("CARGO_PKG_VERSION"))
        .about(ABOUT)
        .subcommand_required(true)
        .arg_required_else_help(true)
        .subcommands(verbs.iter().map(subcommand))
        .subcommand(Command::new(MCP).about(SERVING))
        .subcommand(Command::new(WEB).about(VIEWING).arg(port()))
        .subcommand(hosting())
        .subcommand(supervising(
            RUN,
            RUNNING,
            "the command and its arguments, best after --",
        ))
        .subcommand(working())
}

fn port() -> Arg {
    Arg::new(PORT)
        .long(PORT)
        .help("the port to listen on, on 127.0.0.1; 0 picks a free one")
        .value_parser(value_parser!(u16))
        .default_value("0")
}

fn hosting() -> Command {
    let command = Arg::new(COMMAND)
        .num_args(1..)
        .trailing_var_arg(true)
        .allow_hyphen_values(true)
        .help(
            "the command that starts an agent for one job, after --, with {brief} or {file} as hypha work takes it; \
             without a command only the view is served",
        );
    Command::new(SERVE)
        .about(HOSTING)
        .arg(port())
        .arg(count(WORKERS, "how many agents work at once", "1"))
        .arg(count(RUNS, "how many runs to start before the scheduler pauses", "30"))
        .arg(count(
            EVERY,
            "how many seconds lie between two looks at the project",
            "5",
        ))
        .arg(command)
}

fn count(name: &'static str, help: &'static str, default: &'static str) -> Arg {
    Arg::new(name)
        .long(name)
        .help(help)
        .value_parser(value_parser!(u64).range(1..))
        .default_value(default)
}

fn working() -> Command {
    let task = Arg::new(TASK)
        .long(TASK)
        .help("give the agent this task, like t-9k2q, instead of the best ready one");
    let worded = "the command and its arguments after --, with {brief} where the agent's harness takes its prompt, or \
                  {file} for the path of a file that holds it";
    supervising(WORK, WORKING, worded).arg(task)
}

fn supervising(name: &'static str, about: &'static str, worded: &'static str) -> Command {
    let named = Arg::new(NAMED)
        .required(true)
        .help("the agent's name, which the command gets in HYPHA_AGENT");
    let command = Arg::new(COMMAND)
        .required(true)
        .num_args(1..)
        .trailing_var_arg(true)
        .allow_hyphen_values(true)
        .help(worded);
    Command::new(name).about(about).arg(named).arg(command)
}

fn subcommand(verb: &'static Verb) -> Command {
    Command::new(verb.name)
        .about(verb.summary)
        .args(verb.parameters.iter().map(argument))
}

fn argument(parameter: &'static Parameter) -> Arg {
    let named = Arg::new(parameter.name)
        .help(parameter.summary)
        .required(parameter.required);
    let placed = if parameter.positional {
        named
    } else {
        named.long(parameter.name)
    };
    match parameter.form {
        Form::Text => placed.action(ArgAction::Set),
        Form::Number => placed
            .action(ArgAction::Set)
            .value_parser(value_parser!(i64))
            .allow_negative_numbers(true),
        Form::Flag => placed.action(ArgAction::SetTrue),
        Form::List => placed
            .action(ArgAction::Append)
            .help(format!("{}; repeat --{} for more", parameter.summary, parameter.name)),
        Form::Choice(choices) => placed
            .action(ArgAction::Set)
            .value_parser(PossibleValuesParser::new(choices.iter().copied())),
    }
}
