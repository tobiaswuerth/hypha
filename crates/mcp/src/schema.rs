use hypha_app::{Form, Parameter, VERBS, Verb};
use rmcp::model::{JsonObject, Tool};
use rmcp::serde_json::Value;

#[must_use]
pub fn offered(allowed: Option<&[String]>) -> Vec<&'static Verb> {
    VERBS
        .iter()
        .filter(|verb| verb.agents)
        .filter(|verb| allowed.is_none_or(|names| names.iter().any(|name| name == verb.name)))
        .collect()
}

#[must_use]
pub fn tools(allowed: Option<&[String]>) -> Vec<Tool> {
    offered(allowed).into_iter().map(tool).collect()
}

#[must_use]
pub fn tool(verb: &Verb) -> Tool {
    Tool::new(verb.name, verb.summary, schema(verb.parameters))
}

fn schema(parameters: &[Parameter]) -> JsonObject {
    let mut properties = JsonObject::new();
    for parameter in parameters {
        properties.insert(parameter.name.to_owned(), Value::Object(property(parameter)));
    }
    let required: Vec<Value> = parameters
        .iter()
        .filter(|parameter| parameter.required)
        .map(|parameter| Value::from(parameter.name))
        .collect();
    let mut schema = JsonObject::new();
    schema.insert("type".to_owned(), Value::from("object"));
    schema.insert("properties".to_owned(), Value::Object(properties));
    if !required.is_empty() {
        schema.insert("required".to_owned(), Value::Array(required));
    }
    schema
}

fn property(parameter: &Parameter) -> JsonObject {
    let mut property = JsonObject::new();
    let kind = match parameter.form {
        Form::Text | Form::Choice(_) => "string",
        Form::Number => "integer",
        Form::Flag => "boolean",
        Form::List => "array",
    };
    property.insert("type".to_owned(), Value::from(kind));
    if parameter.form == Form::List {
        let mut items = JsonObject::new();
        items.insert("type".to_owned(), Value::from("string"));
        property.insert("items".to_owned(), Value::Object(items));
    }
    if let Form::Choice(choices) = parameter.form {
        let choices: Vec<Value> = choices.iter().copied().map(Value::from).collect();
        property.insert("enum".to_owned(), Value::Array(choices));
    }
    property.insert("description".to_owned(), Value::from(parameter.summary));
    property
}
