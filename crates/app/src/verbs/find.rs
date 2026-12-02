use hypha_domain::answers::Failure;
use hypha_domain::fields::area;
use hypha_domain::kinds::{KIND_NAMES, kind_of};
use hypha_domain::relations::{RELATION_NAMES, relation_of};
use hypha_domain::render::found::{Hit, Matches, found, limited};
use hypha_domain::statuses::{Status, status_among};
use hypha_domain::values::Node;
use hypha_store::{Filter, Ledger};

use crate::graph::{derived, last_checkpoint};
use crate::table::{Context, Opening, Parameter, Tail, Verb};

const PARAMETERS: [Parameter; 11] = [
    Parameter::text(
        "text",
        "words to look for in titles and bodies, each also as the start of a longer word",
    )
    .positional(),
    Parameter::choice("kind", "only nodes of this kind", &KIND_NAMES),
    Parameter::text("status", "only nodes in this status, like open or stated"),
    Parameter::text("area", "only nodes in this area or below it, like topic/subtopic"),
    Parameter::text("owner", "only tasks this agent holds"),
    Parameter::text("author", "only nodes this agent added"),
    Parameter::text("to", "only questions and hints to this agent, human or all"),
    Parameter::text("linked", "only nodes linked to this node, either way, like t-9k2q"),
    Parameter::choice("relation", "only nodes linked by this relation", &RELATION_NAMES),
    Parameter::number(
        "since",
        "only nodes changed after this change number, the one a cut delta names",
    ),
    Parameter::number("limit", "how many to list: 20 unless given, at most 100"),
];

pub const FIND: Verb = Verb {
    name: "find",
    summary: "Which nodes match these words or filters?",
    agents: true,
    tail: Tail::Appended,
    opening: Opening::Find,
    parameters: &PARAMETERS,
    run,
    salvage: None,
};

pub fn run(ledger: &mut Ledger<'_>, context: &Context<'_>) -> Result<String, Failure> {
    let call = context.call;
    let given = &call.arguments;
    let kind = given.text("kind").map(kind_of).transpose()?;
    let filter = Filter {
        kind,
        status: given.text("status").map(|name| status_among(kind, name)).transpose()?,
        area: given.text("area").map(area).transpose()?,
        owner: given.text("owner").map(str::to_owned),
        author: given.text("author").map(str::to_owned),
        recipient: given.text("to").map(str::to_owned),
        linked: given.text("linked").map(str::to_owned),
        relation: given.text("relation").map(relation_of).transpose()?,
        since: given.number("since"),
    };
    let (nodes, partial) = match given.text("text") {
        Some(text) => {
            let found = ledger.search(text, &filter)?;
            (found.nodes, found.partial)
        }
        None => (ledger.nodes(&filter)?, false),
    };
    let total = nodes.len();
    let mut hits = Vec::new();
    for node in nodes.into_iter().take(limited(given.number("limit"))) {
        hits.push(hit(ledger, node)?);
    }
    Ok(found(&Matches {
        hits,
        total,
        partial,
        now: call.now,
    }))
}

fn hit(ledger: &Ledger<'_>, node: Node) -> Result<Hit, Failure> {
    let checkpoint = if node.status == Status::Claimed {
        last_checkpoint(ledger, &node.id)?
    } else {
        None
    };
    let sources = derived(ledger, &node.id)?
        .into_iter()
        .map(|source| source.kind)
        .collect();
    Ok(Hit {
        node,
        checkpoint,
        sources,
    })
}
