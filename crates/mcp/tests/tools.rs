use std::error::Error;

use hypha_app::{Arguments, Given, ORIENT, Parameter, VERBS, Verb};
use hypha_domain::answers::Code;
use hypha_mcp::{arguments, offered, tool, tools};
use rmcp::model::JsonObject;
use rmcp::serde_json::{Value, json};

const PARAMETERS: [Parameter; 5] = [
    Parameter::text("id", "the node").positional().required(),
    Parameter::number("count", "how many"),
    Parameter::flag("claim", "take it"),
    Parameter::list("refs", "pointers"),
    Parameter::choice("kind", "what", &["goal", "task"]),
];

const PROBE: Verb = Verb {
    name: "probe",
    summary: "Echo the arguments",
    parameters: &PARAMETERS,
    ..ORIENT
};

fn object(value: &Value) -> Result<JsonObject, Box<dyn Error>> {
    Ok(value.as_object().ok_or("not an object")?.clone())
}

fn named(allowed: Option<&[String]>) -> Vec<String> {
    tools(allowed).into_iter().map(|tool| tool.name.into_owned()).collect()
}

#[test]
fn the_tools_are_the_verbs_for_agents() {
    let verbs: Vec<&str> = VERBS.iter().filter(|verb| verb.agents).map(|verb| verb.name).collect();
    assert_eq!(named(None), verbs);
    let offers: Vec<&str> = offered(None).into_iter().map(|verb| verb.name).collect();
    assert_eq!(offers, verbs);
}

#[test]
fn a_role_is_offered_only_its_actions_in_the_order_of_the_table() {
    let allowed = ["show", "find", "add", "conclude"].map(str::to_owned).to_vec();
    assert_eq!(
        named(Some(&allowed)),
        ["show", "find", "add", "conclude"].map(str::to_owned)
    );
    let none: Vec<String> = Vec::new();
    assert_eq!(named(Some(&none)), Vec::<String>::new());
}

#[test]
fn an_action_that_is_no_tool_for_agents_is_not_offered_even_when_allowed() {
    let allowed = ["drive", "stop", "show"].map(str::to_owned).to_vec();
    assert_eq!(named(Some(&allowed)), ["show"].map(str::to_owned));
}

#[test]
fn a_tool_describes_each_parameter_by_its_form() -> Result<(), Box<dyn Error>> {
    let probe = tool(&PROBE);
    assert_eq!(probe.description.as_deref(), Some("Echo the arguments"));
    let expected = json!({
        "type": "object",
        "properties": {
            "id": {"type": "string", "description": "the node"},
            "count": {"type": "integer", "description": "how many"},
            "claim": {"type": "boolean", "description": "take it"},
            "refs": {"type": "array", "items": {"type": "string"}, "description": "pointers"},
            "kind": {"type": "string", "enum": ["goal", "task"], "description": "what"},
        },
        "required": ["id"],
    });
    assert_eq!(*probe.input_schema, object(&expected)?);
    let bare = json!({"type": "object", "properties": {}});
    assert_eq!(*tool(&ORIENT).input_schema, object(&bare)?);
    Ok(())
}

#[test]
fn json_values_become_arguments_by_their_type() -> Result<(), Box<dyn Error>> {
    let given = json!({
        "id": "t-9k2q",
        "count": 3,
        "claim": true,
        "refs": ["a.rs", "b.rs"],
        "kind": null,
    });
    let expected = Arguments::default()
        .with("id", "t-9k2q")
        .with("count", 3_i64)
        .with("claim", Given::Flag(true))
        .with("refs", vec!["a.rs".to_owned(), "b.rs".to_owned()]);
    assert_eq!(arguments(&object(&given)?)?, expected);
    Ok(())
}

#[test]
fn a_value_of_no_parameter_type_is_refused_naming_it() -> Result<(), Box<dyn Error>> {
    for (value, shown) in [
        (json!({"count": 1.5}), "count is 1.5"),
        (json!({"refs": ["a", 2]}), "refs is [\"a\",2]"),
        (json!({"area": {"a": 1}}), "area is {\"a\":1}"),
    ] {
        let failure = arguments(&object(&value)?).err().ok_or("accepted")?;
        assert_eq!(failure.code, Code::Argument);
        assert!(failure.message.starts_with(shown), "{}", failure.message);
        assert!(
            failure
                .message
                .ends_with("pass a string, a whole number, true or false, or a list of strings")
        );
    }
    Ok(())
}
