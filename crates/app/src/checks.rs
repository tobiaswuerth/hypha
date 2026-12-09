use hypha_domain::answers::{Code, Failure};
use hypha_domain::fields::plain;

use crate::given::{Arguments, Given};
use crate::table::{Form, Parameter, Verb};

pub fn checked(verb: &Verb, given: &Arguments) -> Result<Arguments, Failure> {
    for name in given.names() {
        if !verb.parameters.iter().any(|parameter| parameter.name == name) {
            return Err(unknown(verb, name));
        }
    }
    let mut checked = Arguments::default();
    for parameter in verb.parameters {
        match given.get(parameter.name) {
            Some(value) => checked.insert(parameter.name, converted(parameter, value)?),
            None if parameter.required => return Err(missing(verb, parameter)),
            None => {}
        }
    }
    Ok(checked)
}

fn converted(parameter: &Parameter, given: &Given) -> Result<Given, Failure> {
    match (parameter.form, given) {
        (Form::Text, Given::Text(text)) => Ok(Given::Text(plain(parameter.name, text)?)),
        (Form::List, Given::List(items)) => listed(parameter, items),
        (Form::Flag, Given::Flag(_)) => Ok(given.clone()),
        (Form::Choice(choices), Given::Text(text)) if choices.contains(&text.as_str()) => Ok(given.clone()),
        (Form::Number, Given::Number(number)) => counted(parameter, given, *number),
        (Form::Number, Given::Text(text)) => match text.trim().parse() {
            Ok(number) => counted(parameter, given, number),
            Err(_) => Err(wrong(parameter, given)),
        },
        (Form::Flag, Given::Text(text)) => match text.trim() {
            "true" => Ok(Given::Flag(true)),
            "false" => Ok(Given::Flag(false)),
            _ => Err(wrong(parameter, given)),
        },
        (Form::List, Given::Text(text)) => listed(parameter, core::slice::from_ref(text)),
        _ => Err(wrong(parameter, given)),
    }
}

fn listed(parameter: &Parameter, items: &[String]) -> Result<Given, Failure> {
    items
        .iter()
        .map(|item| plain(parameter.name, item))
        .collect::<Result<Vec<String>, Failure>>()
        .map(Given::List)
}

fn counted(parameter: &Parameter, given: &Given, number: i64) -> Result<Given, Failure> {
    if number < 0 {
        return Err(wrong(parameter, given));
    }
    Ok(Given::Number(number))
}

fn unknown(verb: &Verb, name: &str) -> Failure {
    let names: Vec<&str> = verb.parameters.iter().map(|parameter| parameter.name).collect();
    let fix = if names.is_empty() {
        format!("{} takes none, so leave it out", verb.name)
    } else {
        format!("use one of {}", names.join(", "))
    };
    Failure::new(Code::Argument, format!("{} has no parameter {name}: {fix}", verb.name))
}

fn missing(verb: &Verb, parameter: &Parameter) -> Failure {
    let (name, summary) = (parameter.name, parameter.summary);
    let message = format!("{} needs {name}, {}: {summary}", verb.name, form(parameter.form));
    Failure::new(Code::Argument, message)
}

fn wrong(parameter: &Parameter, given: &Given) -> Failure {
    let (name, summary) = (parameter.name, parameter.summary);
    let message = format!("{name} takes {}, not {given}: {summary}", form(parameter.form));
    Failure::new(Code::Argument, message)
}

fn form(form: Form) -> String {
    match form {
        Form::Text => "a text".to_owned(),
        Form::Number => "a whole number".to_owned(),
        Form::Flag => "true or false".to_owned(),
        Form::List => "a list of texts".to_owned(),
        Form::Choice(choices) => format!("one of {}", choices.join(", ")),
    }
}
