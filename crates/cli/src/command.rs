use clap::builder::PossibleValuesParser;
use clap::{Arg, ArgAction, Command, value_parser};
use hypha_app::{Form, Parameter, SERVE, Verb, WEB};

use crate::{ABOUT, NAME, SERVING, VIEWING};

pub const PORT: &str = "port";

#[must_use]
pub fn command(verbs: &'static [Verb]) -> Command {
    let port = Arg::new(PORT)
        .long(PORT)
        .help("the port to listen on, on 127.0.0.1; 0 picks a free one")
        .value_parser(value_parser!(u16))
        .default_value("0");
    Command::new(NAME)
        .bin_name(NAME)
        .version(env!("CARGO_PKG_VERSION"))
        .about(ABOUT)
        .subcommand_required(true)
        .arg_required_else_help(true)
        .subcommands(verbs.iter().map(subcommand))
        .subcommand(Command::new(SERVE).about(SERVING))
        .subcommand(Command::new(WEB).about(VIEWING).arg(port))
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
