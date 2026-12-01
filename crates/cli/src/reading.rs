use clap::ArgMatches;
use hypha_app::{Arguments, Form, Given, Parameter, Verb};

#[must_use]
pub fn arguments(verb: &Verb, matches: &ArgMatches) -> Arguments {
    let mut arguments = Arguments::default();
    for parameter in verb.parameters {
        if let Some(given) = given(parameter, matches) {
            arguments.insert(parameter.name, given);
        }
    }
    arguments
}

fn given(parameter: &Parameter, matches: &ArgMatches) -> Option<Given> {
    let name = parameter.name;
    match parameter.form {
        Form::Text | Form::Choice(_) => matches.get_one::<String>(name).cloned().map(Given::Text),
        Form::Number => matches.get_one::<i64>(name).copied().map(Given::Number),
        Form::Flag => matches.get_flag(name).then_some(Given::Flag(true)),
        Form::List => matches
            .get_many::<String>(name)
            .map(|values| Given::List(values.cloned().collect())),
    }
}
