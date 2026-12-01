use hypha_app::{Arguments, Given};
use hypha_domain::answers::{Code, Failure};
use rmcp::model::JsonObject;
use rmcp::serde_json::Value;

pub fn arguments(object: &JsonObject) -> Result<Arguments, Failure> {
    let mut arguments = Arguments::default();
    for (name, value) in object {
        if let Some(given) = given(name, value)? {
            arguments.insert(name, given);
        }
    }
    Ok(arguments)
}

fn given(name: &str, value: &Value) -> Result<Option<Given>, Failure> {
    let given = match value {
        Value::Null => None,
        Value::String(text) => Some(Given::Text(text.clone())),
        Value::Bool(flag) => Some(Given::Flag(*flag)),
        Value::Number(number) => Some(Given::Number(number.as_i64().ok_or_else(|| wrong(name, value))?)),
        Value::Array(items) => Some(Given::List(texts(name, value, items)?)),
        Value::Object(_) => return Err(wrong(name, value)),
    };
    Ok(given)
}

fn texts(name: &str, value: &Value, items: &[Value]) -> Result<Vec<String>, Failure> {
    let mut texts = Vec::new();
    for item in items {
        let text = item.as_str().ok_or_else(|| wrong(name, value))?;
        texts.push(text.to_owned());
    }
    Ok(texts)
}

fn wrong(name: &str, value: &Value) -> Failure {
    let message = format!(
        "{name} is {value}, which no parameter takes: pass a string, a whole number, true or false, or a list of strings"
    );
    Failure::new(Code::Argument, message)
}
