use std::error::Error;

use hypha_app::{ADD, Arguments, Call, Setting, Verb, perform};
use hypha_domain::answers::Failure;
use hypha_domain::values::Node;
use hypha_store::{find, read};

pub fn act(verb: &Verb, call: &Call, arguments: Arguments) -> Result<String, Failure> {
    perform(
        verb,
        &Call {
            arguments,
            ..call.clone()
        },
    )
}

pub fn added(call: &Call, kind: &str, title: &str, more: Arguments) -> Result<String, Box<dyn Error>> {
    let answer = act(&ADD, call, more.with("kind", kind).with("title", title))?;
    let id = answer
        .strip_prefix("added ")
        .and_then(|rest| rest.split_whitespace().next())
        .ok_or("no id in the answer")?;
    Ok(id.to_owned())
}

pub fn stored(setting: &Setting, id: &str) -> Result<Node, Box<dyn Error>> {
    let site = find(&setting.directory)?;
    let node = read(&site, |ledger| ledger.node(id))?.ok_or("no such node")?;
    Ok(node)
}
