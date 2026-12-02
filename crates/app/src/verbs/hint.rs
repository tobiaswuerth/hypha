use hypha_domain::answers::Failure;
use hypha_domain::fields::{awaited, hint_text, recipient};
use hypha_domain::kinds::Kind;
use hypha_domain::relations::{Item, Relation};
use hypha_domain::render::outcomes::{Outcome, linked, outcome};
use hypha_domain::values::{EVERYONE, Node, Operation};
use hypha_store::Ledger;

use crate::graph::{create, known, recipients};
use crate::links::connect;
use crate::table::{Context, Opening, Parameter, Tail, Verb};

const ON: &str = "on";

const PARAMETERS: [Parameter; 3] = [
    Parameter::text("text", "the hint: its first line is the title, the rest the body")
        .positional()
        .required(),
    Parameter::text("to", "who gets it: an agent's name, human or all, the default"),
    Parameter::text(
        "on",
        "the node it is about, like t-9k2q; a hint on a claimed task goes to its owner unless --to says otherwise",
    ),
];

pub const HINT: Verb = Verb {
    name: "hint",
    summary: "Tell one agent or all of them what to look at",
    agents: false,
    tail: Tail::Without,
    opening: Opening::Find,
    parameters: &PARAMETERS,
    run,
    salvage: None,
};

pub fn run(ledger: &mut Ledger<'_>, context: &Context<'_>) -> Result<String, Failure> {
    let call = context.call;
    let given = &call.arguments;
    let (title, body) = hint_text(given.text("text").unwrap_or_default())?;
    let on = given.text(ON).map(|id| known(ledger, id)).transpose()?;
    let known = recipients(ledger)?;
    let to = match (given.text("to"), &on) {
        (Some(name), _) => recipient(name, &known)?,
        (None, Some(node)) => node
            .claim
            .as_ref()
            .map_or(EVERYONE, |claim| claim.owner.as_str())
            .to_owned(),
        (None, None) => EVERYONE.to_owned(),
    };
    let draft = Node {
        body,
        recipient: to.clone(),
        ..Node::new("", Kind::Hint, &title)
    };
    let hint = create(ledger, call, &draft, Operation::Hint, 0)?;
    let mut links = Vec::new();
    if let Some(node) = on {
        let item = Item {
            label: ON.to_owned(),
            ..Item::new(Relation::Relates, &node.id)
        };
        connect(ledger, call, &hint, &item)?;
        links.push(linked(item.relation, &item.id, &item.label));
    }
    let mut answer = Outcome::new("sent", hint);
    answer.notes.push(format!("to {to}"));
    answer.links = links;
    answer.warnings.extend(awaited(&answer.node, &known));
    Ok(outcome(&answer))
}
