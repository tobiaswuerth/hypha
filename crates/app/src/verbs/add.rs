use std::collections::BTreeSet;

use hypha_domain::answers::Failure;
use hypha_domain::drive::drive;
use hypha_domain::fields::{
    DEFAULT_PRIORITY, area, awaited, body, criterion, joined, priority, recipient, refs, tags, title, within,
};
use hypha_domain::kinds::{KIND_NAMES, Kind, kind_of};
use hypha_domain::places::{nested, placed};
use hypha_domain::planning::{room, sourced, widened};
use hypha_domain::policy::policy;
use hypha_domain::profiles::profile;
use hypha_domain::relations::{Item, Relation, answering, item};
use hypha_domain::render::outcomes::{Outcome, claimed, linked, new_area, no_area, no_goal, outcome, split, two_tasks};
use hypha_domain::render::proofs::set;
use hypha_domain::render::show::unproven;
use hypha_domain::rules::alike;
use hypha_domain::statuses::Status;
use hypha_domain::values::{EVERYONE, Node, Operation};
use hypha_domain::work::stated;
use hypha_store::{Filter, Ledger};

use crate::Call;
use crate::graph::{create, derived, known, recipients};
use crate::links::connect;
use crate::overview::grounded;
use crate::places::chain;
use crate::proofs::asked;
use crate::table::{Context, Opening, Parameter, Tail, Verb};

const PARAMETERS: [Parameter; 17] = [
    Parameter::choice("kind", "what the node is", &KIND_NAMES)
        .positional()
        .required(),
    Parameter::text("title", "one line of at most 120 characters that says what it holds")
        .positional()
        .required(),
    Parameter::text(
        "body",
        "the details, at most 1200 characters; name a file with --refs for the rest",
    ),
    Parameter::text(
        "area",
        "where it belongs, a path like topic/subtopic; the area of its parent, or of your one claimed task, unless \
         given",
    ),
    Parameter::text(
        "criterion",
        "how to tell: when a goal is met, a task is done, a hypothesis holds; goals and tasks need one",
    ),
    Parameter::text(
        "check",
        "for a goal, set by the human: a command whose exit code 0 shows it is reached; Hypha runs it and marks the \
         goal met once it passes",
    ),
    Parameter::text("to", "who a question or hint is for: an agent's name, human or all"),
    Parameter::text("parent", "the goal or task it is part of, like g-1a2b"),
    Parameter::text(
        "supersedes",
        "the finding, decision or summary it replaces, like f-31cq",
    ),
    Parameter::list("tags", "one-word labels"),
    Parameter::list("refs", "pointers to the evidence, like src/a.rs#L10-20"),
    Parameter::list(
        "from",
        "nodes it derives from, like f-31cq; your one claimed task unless given",
    ),
    Parameter::list(
        "after",
        "nodes that block this task until they are settled, like t-4b1q",
    ),
    Parameter::list("blocks", "open tasks this node blocks, like t-4b1q"),
    Parameter::list(
        "link",
        "more links: \"answers:q-4p1q\" answers a question, \"supersedes:f-31cq\" or \"relates:t-9k2q:<label>\"",
    ),
    Parameter::number("priority", "1 (high) to 3 (low); 2 unless given"),
    Parameter::flag("distinct", "add it even though a similar node exists"),
];

pub const ADD: Verb = Verb {
    name: "add",
    summary: "Record a goal, task, question, hypothesis, finding, decision, hint or summary",
    agents: true,
    tail: Tail::Appended,
    opening: Opening::Find,
    parameters: &PARAMETERS,
    run,
    salvage: None,
};

struct Addition {
    draft: Node,
    items: BTreeSet<Item>,
    notes: Vec<String>,
}

pub fn run(ledger: &mut Ledger<'_>, context: &Context<'_>) -> Result<String, Failure> {
    let call = context.call;
    let given = &call.arguments;
    let addition = addition(ledger, call)?;
    let draft = &addition.draft;
    fenced(ledger, call, draft)?;
    grounded(ledger, &call.actor, draft)?;
    let targets: Vec<String> = addition
        .items
        .iter()
        .map(|item| item.id.clone())
        .chain(given.list("after").iter().cloned())
        .collect();
    let found = ledger.similar(draft.kind, &draft.title)?;
    let pairs = found
        .into_iter()
        .map(|similar| (similar.node, similar.strong))
        .collect();
    let distinct = given.flag("distinct") || answering(&addition.items);
    let similar = alike(draft.kind, pairs, &targets, distinct)?;
    if draft.kind == Kind::Task {
        sources(ledger, call)?;
        leashed(ledger, call)?;
    }
    let check = asked(call, draft.kind)?;
    let others = others(ledger, &draft.area)?;
    let node = create(ledger, call, &addition.draft, Operation::Add, 0)?;
    let mut answer = Outcome::new("added", node.clone());
    if let Some(command) = check {
        ledger.set_check(&node.id, &command)?;
        answer.notes.push(set(&command));
    }
    for item in &addition.items {
        answer.effects.extend(connect(ledger, call, &node, item)?);
        answer.links.push(linked(item.relation, &item.id, &item.label));
    }
    for id in given.list("after") {
        let blocker = known(ledger, id)?;
        answer
            .effects
            .extend(connect(ledger, call, &blocker, &Item::new(Relation::Blocks, &node.id))?);
        answer.links.push(format!("after {id}"));
    }
    let parented = addition.items.iter().any(|item| item.relation == Relation::PartOf);
    answer.warnings = warnings(ledger, &node, &others, parented)?;
    answer.node = known(ledger, &node.id)?;
    answer.notes = addition.notes;
    answer.similar = similar;
    Ok(outcome(&answer))
}

fn fenced(ledger: &Ledger<'_>, call: &Call, draft: &Node) -> Result<(), Failure> {
    let parent = call.arguments.text("parent");
    placed(&call.actor, draft.kind, parent)?;
    let Some(id) = parent else {
        return Ok(());
    };
    let whole = known(ledger, id)?;
    let part = Node {
        author: call.actor.clone(),
        ..draft.clone()
    };
    nested(&call.actor, &part, &whole, &chain(ledger, whole.clone())?)
}

fn sources(ledger: &Ledger<'_>, call: &Call) -> Result<(), Failure> {
    let Some(name) = call.setting.role.as_deref() else {
        return Ok(());
    };
    let given = &call.arguments;
    let parent = given.text("parent").map(|id| ledger.node(id)).transpose()?.flatten();
    sourced(profile(name)?, parent.map(|node| node.kind), given.list("from"))
}

fn leashed(ledger: &Ledger<'_>, call: &Call) -> Result<(), Failure> {
    let Some(name) = call.setting.role.as_deref() else {
        return Ok(());
    };
    let Some(job) = ledger.live_job(&call.actor)? else {
        return Ok(());
    };
    let added = ledger
        .nodes(&Filter {
            kind: Some(Kind::Task),
            ..Filter::default()
        })?
        .iter()
        .filter(|task| task.author == call.actor && task.created_at >= job.started_at)
        .count();
    let settings = ledger.settings()?;
    room(
        profile(name)?,
        added,
        widened(policy(&settings), drive(&settings).agents).tasks,
    )
}

fn addition(ledger: &Ledger<'_>, call: &Call) -> Result<Addition, Failure> {
    let given = &call.arguments;
    let kind = kind_of(given.text("kind").unwrap_or_default())?;
    let claims = ledger.claims(&call.actor)?;
    let deriving = !matches!(kind, Kind::Goal | Kind::Task | Kind::Hint);
    let held = if claims.len() == 1 { claims.first() } else { None };
    let parent = match given.text("parent") {
        Some(id) => ledger.node(id)?,
        None => None,
    };
    let inherited = parent.as_ref().is_some_and(|above| !above.area.is_empty());
    let (from, place) = (given.list("from"), given.text("area"));
    let mut notes: Vec<String> = held
        .and_then(|task| claimed(task, deriving && from.is_empty(), place.is_none() && !inherited))
        .into_iter()
        .collect();
    if let (Some(task), Some(above), Kind::Task) = (held, &parent, kind)
        && task.id == above.id
    {
        notes.push(split(&task.id));
    }
    let derived: Vec<String> = match held {
        Some(task) if deriving && from.is_empty() => vec![task.id.clone()],
        _ => from.to_vec(),
    };
    let draft = Node {
        body: body(given.text("body").unwrap_or_default())?,
        area: match (place, &parent, held) {
            (Some(text), _, _) => area(text)?,
            (None, Some(above), _) if inherited => above.area.clone(),
            (None, _, Some(task)) => task.area.clone(),
            (None, _, None) => String::new(),
        },
        tags: tags(given.list("tags"))?,
        refs: refs(given.list("refs"))?,
        criterion: criterion(kind, given.text("criterion").unwrap_or_default())?,
        recipient: addressed(ledger, kind, given.text("to"))?,
        priority: given
            .number("priority")
            .map(priority)
            .transpose()?
            .unwrap_or(DEFAULT_PRIORITY),
        ..Node::new(
            "",
            kind,
            &stated(kind, title(given.text("title").unwrap_or_default())?)?,
        )
    };
    let mut items: BTreeSet<Item> = BTreeSet::new();
    items.extend(given.text("parent").map(|id| Item::new(Relation::PartOf, id)));
    items.extend(derived.iter().map(|id| Item::new(Relation::DerivedFrom, id)));
    items.extend(given.list("blocks").iter().map(|id| Item::new(Relation::Blocks, id)));
    items.extend(given.text("supersedes").map(|id| Item::new(Relation::Supersedes, id)));
    for text in given.list("link") {
        items.insert(item(text)?);
    }
    if kind == Kind::Summary {
        let current = summaries(ledger, &draft.area)?;
        items.extend(
            current
                .iter()
                .map(|summary| Item::new(Relation::Supersedes, &summary.id)),
        );
    }
    Ok(Addition { draft, items, notes })
}

fn addressed(ledger: &Ledger<'_>, kind: Kind, to: Option<&str>) -> Result<String, Failure> {
    match to {
        Some(name) => recipient(name, &recipients(ledger)?),
        None if kind == Kind::Hint => Ok(EVERYONE.to_owned()),
        None => Ok(String::new()),
    }
}

fn summaries(ledger: &Ledger<'_>, area: &str) -> Result<Vec<Node>, Failure> {
    let filter = Filter {
        kind: Some(Kind::Summary),
        status: Some(Status::Current),
        ..Filter::default()
    };
    let current = ledger.nodes(&filter)?;
    Ok(current.into_iter().filter(|summary| summary.area == area).collect())
}

fn others(ledger: &Ledger<'_>, area: &str) -> Result<Vec<String>, Failure> {
    if area.is_empty() {
        return Ok(Vec::new());
    }
    let areas = ledger.areas()?;
    if areas.iter().any(|known| within(known, area)) {
        return Ok(Vec::new());
    }
    Ok(areas)
}

fn warnings(ledger: &Ledger<'_>, node: &Node, others: &[String], parented: bool) -> Result<Vec<String>, Failure> {
    let sources: Vec<Kind> = derived(ledger, &node.id)?.iter().map(|source| source.kind).collect();
    let mut warnings = Vec::new();
    if node.lacks_evidence(&sources) {
        warnings.push(unproven(&node.id));
    }
    if node.kind == Kind::Task {
        if !parented {
            warnings.push(no_goal(&node.id));
        }
        warnings.extend(joined(&node.title).map(|joiner| two_tasks(&node.id, joiner)));
    }
    if !others.is_empty() {
        warnings.push(new_area(&node.id, &node.area, others));
    }
    if node.area.is_empty() && !matches!(node.kind, Kind::Goal | Kind::Hint) {
        warnings.push(no_area(&node.id));
    }
    if !node.recipient.is_empty() {
        warnings.extend(awaited(node, &recipients(ledger)?));
    }
    Ok(warnings)
}
