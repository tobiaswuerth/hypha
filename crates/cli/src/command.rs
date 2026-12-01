use clap::builder::PossibleValuesParser;
use clap::{Arg, ArgAction, Command, value_parser};
use hypha_app::{Form, Parameter, SERVE, Verb};

use crate::{ABOUT, NAME, SERVING};

#[must_use]
pub fn command(verbs: &'static [Verb]) -> Command {
    Command::new(NAME)
        .bin_name(NAME)
        .version(env!("CARGO_PKG_VERSION"))
        .about(ABOUT)
        .subcommand_required(true)
        .arg_required_else_help(true)
        .subcommands(verbs.iter().map(subcommand))
        .subcommand(Command::new(SERVE).about(SERVING))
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
        Form::List => placed.action(ArgAction::Append),
        Form::Choice(choices) => placed
            .action(ArgAction::Set)
            .value_parser(PossibleValuesParser::new(choices.iter().copied())),
    }
}
