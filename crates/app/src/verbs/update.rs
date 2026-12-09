use hypha_domain::answers::{Code, Failure};
use hypha_domain::fields::{
    FIELDS, Field, acknowledging, area, awaited, body, changeable, criterion, priority, recipient, refs, tags, title,
};
use hypha_domain::places::{kept, placeable, reopened};
use hypha_domain::relations::{Relation, item};
use hypha_domain::render::delta::freed;
use hypha_domain::render::outcomes::{Outcome, freed_from, linked, outcome, was_retracted};
use hypha_domain::render::proofs::set;
use hypha_domain::rules::{companions, moved_for, retraction, seize, verification, versioned};
use hypha_domain::statuses::{Status, Transition, moved, status_of, transition};
use hypha_domain::tidy::REVIEW_CLEARED;
use hypha_domain::values::{Node, Operation};
use hypha_store::Ledger;

use crate::graph::{known, last_checkpoint, log, recipients};
use crate::links::{connect, disconnect, mark};
use crate::places::{anchors, below};
use crate::proofs::{asked, guarded};
use crate::table::{Context, Opening, Parameter, Tail, Verb};
use crate::{Call, HUMAN};

const TEST: &str = "test";

const PARAMETERS: [Parameter; 17] = [
    Parameter::text("id", "the node's id, like t-9k2q")
        .positional()
        .required(),
    Parameter::number(
        "version",
        "the version you read with show; needed to change title, body or criterion",
    ),
    Parameter::text(
        "status",
        "the new status, like dropped or verified; claiming and finishing a task have verbs of their own",
    ),
    Parameter::text("title", "a new title of one line"),
    Parameter::text("body", "a new body"),
    Parameter::text("criterion", "a new criterion; a hypothesis takes one once"),
    Parameter::text("area", "a new area, a path like topic/subtopic"),
    Parameter::text("to", "a new recipient: an agent's name, human or all"),
    Parameter::text(
        "check",
        "for a goal, set by the human: a new command whose exit code 0 shows it is reached",
    ),
    Parameter::text(
        TEST,
        "with --status verified: the test that checks the finding, like parse_spans",
    ),
    Parameter::text("reason", "why the status changes; needed to retract"),
    Parameter::number("priority", "1 (high) to 3 (low)"),
    Parameter::list("tags", "one-word labels that replace the old ones"),
    Parameter::list("refs", "more pointers to evidence, like src/a.rs#L10-20"),
    Parameter::list(
        "link",
        "new links: \"answers:q-4p1q\" answers a question, \"supersedes:f-31cq\" or \"relates:t-9k2q:<label>\"",
    ),
    Parameter::list("unlink", "links to remove, like \"answers:q-4p1q\""),
    Parameter::flag("reviewed", "clear the review mark once you checked the node"),
];

pub const UPDATE: Verb = Verb {
    name: "update",
    summary: "Change a node's fields, status or links",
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
    let node = known(ledger, given.text("id").unwrap_or_default())?;
    let status = given
        .text("status")
        .map(|name| status_of(node.kind, name))
        .transpose()?;
    companions(status, given.text("reason"), given.text(TEST))?;
    guarded(ledger, call, &node, status)?;
    if status.is_some() {
        reopened(&call.actor, &node)?;
    }
    let check = asked(call, node.kind)?;
    let (edited, fields) = edited(ledger, &node, call)?;
    versioned(&node, given.number("version"), &fields)?;
    let (links, unlinks, reviewed) = (given.list("link"), given.list("unlink"), given.flag("reviewed"));
    let unchanged = fields.is_empty() && status.is_none() && check.is_none();
    if unchanged && links.is_empty() && unlinks.is_empty() && !reviewed {
        let message = format!(
            "update {} names nothing to change: pass a field such as --title, or --status, --link, --unlink or \
             --reviewed",
            node.id
        );
        return Err(Failure::new(Code::Argument, message));
    }
    let mut answer = Outcome::new("updated", node.clone());
    if !fields.is_empty() {
        let names: Vec<&str> = fields.iter().map(|field| field.name()).collect();
        ledger.set_fields(&edited)?;
        log(ledger, call, &node.id, Operation::Edit, names.join(", "))?;
        answer.notes.push(format!("changed {}", names.join(", ")));
    }
    if let Some(command) = check {
        ledger.set_check(&node.id, &command)?;
        answer.notes.push(set(&command));
    }
    if let Some(to) = status {
        answer.effects.extend(shift(ledger, call, &node, to)?);
        answer.notes.push(format!("moved {}", moved(node.status, to)));
    }
    let unplacing = unlinks
        .iter()
        .any(|text| item(text).is_ok_and(|each| each.relation == Relation::PartOf));
    let watched = if unplacing { watch(ledger, &node)? } else { Vec::new() };
    let current = known(ledger, &node.id)?;
    for text in links {
        let item = item(text)?;
        answer.effects.extend(connect(ledger, call, &current, &item)?);
        answer.links.push(linked(item.relation, &item.id, &item.label));
    }
    for text in unlinks {
        let item = item(text)?;
        answer.effects.extend(disconnect(ledger, call, &current, &item)?);
        answer
            .notes
            .push(format!("unlinked {}", linked(item.relation, &item.id, "")));
    }
    if unplacing {
        let (nodes, before): (Vec<Node>, Vec<bool>) = watched.into_iter().unzip();
        let after = anchors(ledger, &nodes)?;
        let changed: Vec<(Node, bool, bool)> = nodes
            .into_iter()
            .zip(before.into_iter().zip(after))
            .map(|(each, (was, is))| (each, was, is))
            .collect();
        kept(&call.actor, &current, &changed)?;
    }
    if reviewed {
        clear(ledger, call, &node.id)?;
        answer.notes.push("review mark cleared".to_owned());
    }
    answer.node = known(ledger, &node.id)?;
    if given.text("to").is_some() {
        answer.warnings.extend(awaited(&answer.node, &recipients(ledger)?));
    }
    Ok(outcome(&answer))
}

fn watch(ledger: &Ledger<'_>, node: &Node) -> Result<Vec<(Node, bool)>, Failure> {
    let mut nodes = vec![node.clone()];
    nodes.extend(below(ledger, &node.id)?);
    nodes.retain(|each| placeable(each.kind));
    let held = anchors(ledger, &nodes)?;
    Ok(nodes.into_iter().zip(held).collect())
}

fn edited(ledger: &Ledger<'_>, node: &Node, call: &Call) -> Result<(Node, Vec<Field>), Failure> {
    let given = &call.arguments;
    let mut fields = Vec::new();
    for field in FIELDS {
        let tested = field == Field::Refs && given.get(TEST).is_some();
        if given.get(field.name()).is_some() || tested {
            changeable(node, field)?;
            fields.push(field);
        }
    }
    let mut edited = Node {
        updated_at: call.now,
        ..node.clone()
    };
    if let Some(text) = given.text("title") {
        edited.title = title(text)?;
    }
    if let Some(text) = given.text("body") {
        edited.body = body(text)?;
    }
    if let Some(text) = given.text("criterion") {
        edited.criterion = criterion(node.kind, text)?;
    }
    if let Some(text) = given.text("area") {
        edited.area = area(text)?;
    }
    if let Some(name) = given.text("to") {
        edited.recipient = recipient(name, &recipients(ledger)?)?;
    }
    if let Some(value) = given.number("priority") {
        edited.priority = priority(value)?;
    }
    if given.get("tags").is_some() {
        edited.tags = tags(given.list("tags"))?;
    }
    let tested: Vec<String> = given
        .text(TEST)
        .map(|name| format!("test:{}", name.trim()))
        .into_iter()
        .collect();
    edited.refs = refs(&[edited.refs, given.list("refs").to_vec(), tested].concat())?;
    Ok((edited, fields))
}

fn shift(ledger: &mut Ledger<'_>, call: &Call, node: &Node, to: Status) -> Result<Vec<String>, Failure> {
    let given = &call.arguments;
    let (id, reason) = (node.id.as_str(), given.text("reason"));
    acknowledging(node, to, &call.actor)?;
    match (transition(node, to)?, to) {
        (Transition::Freeing, _) => free(ledger, call, node, to),
        (Transition::Manual, Status::Verified) => {
            let detail = verification(node, &call.actor, given.text(TEST))?;
            ledger.set_status(id, to, call.now)?;
            log(ledger, call, id, Operation::Verify, detail)?;
            Ok(Vec::new())
        }
        (Transition::Manual, Status::Retracted) => {
            let detail = retraction(node, reason)?;
            ledger.set_status(id, to, call.now)?;
            log(ledger, call, id, Operation::Retract, detail)?;
            let cause = was_retracted(id, reason.unwrap_or_default().trim());
            Ok(mark(ledger, call, id, None, &cause)?.into_iter().collect())
        }
        (Transition::Manual, _) => {
            ledger.set_status(id, to, call.now)?;
            log(ledger, call, id, Operation::Status, moved_for(node.status, to, reason))?;
            Ok(Vec::new())
        }
    }
}

fn free(ledger: &mut Ledger<'_>, call: &Call, task: &Node, to: Status) -> Result<Vec<String>, Failure> {
    let id = task.id.as_str();
    let checkpoint = last_checkpoint(ledger, id)?;
    seize(task, &call.actor, call.actor == HUMAN, checkpoint, call.now)?;
    ledger.set_status(id, to, call.now)?;
    let mut effects = Vec::new();
    if let Some(claim) = task.claim.as_ref().filter(|claim| claim.owner != call.actor) {
        log(ledger, call, id, Operation::Release, freed(&claim.owner))?;
        effects.push(freed_from(id, &claim.owner));
    }
    let detail = moved_for(Status::Claimed, to, call.arguments.text("reason"));
    log(ledger, call, id, Operation::Status, detail)?;
    Ok(effects)
}

fn clear(ledger: &mut Ledger<'_>, call: &Call, id: &str) -> Result<(), Failure> {
    if !ledger.set_review(id, false, call.now)? {
        let message = format!("{id} is not marked for review: nothing to clear");
        return Err(Failure::new(Code::Refused, message));
    }
    log(ledger, call, id, Operation::Edit, REVIEW_CLEARED.to_owned())?;
    Ok(())
}
