use hypha_domain::answers::{Code, Failure};
use hypha_domain::overview::succeeds;
use hypha_domain::places::{circular, nested};
use hypha_domain::relations::{Item, Relation, admit, detach};
use hypha_domain::render::outcomes::{
    answered, answered_by, derives, flagged, kept, linked, marked, reopened, superseded, takes_place, unanswered,
    was_superseded,
};
use hypha_domain::statuses::Status;
use hypha_domain::values::{Link, Node, Operation};
use hypha_domain::waiting::closing;
use hypha_store::Ledger;

use crate::Call;
use crate::graph::{known, log, successor};
use crate::places::chain;
use crate::waits::waits;

pub fn connect(ledger: &mut Ledger<'_>, call: &Call, source: &Node, item: &Item) -> Result<Vec<String>, Failure> {
    let target = known(ledger, &item.id)?;
    let successor = successor(ledger, &target)?;
    admit(source, &target, item.relation, successor.as_deref())?;
    if item.relation == Relation::Supersedes {
        succeeds(&call.actor, source, &target)?;
    }
    let link = Link {
        label: item.label.clone(),
        author: call.actor.clone(),
        seq: ledger.newest()?.saturating_add(1),
        ..Link::new(&source.id, item.relation, &target.id)
    };
    if item.relation == Relation::PartOf {
        circular(&ledger.links_by(Relation::PartOf)?, &link)?;
        nested(&call.actor, source, &target, &chain(ledger, target.clone())?)?;
    }
    if matches!(item.relation, Relation::Blocks | Relation::PartOf) {
        let mut waits = waits(ledger)?;
        waits.nodes.extend([source.clone(), target.clone()]);
        closing(&waits.nodes, &waits.links, &link, ledger.begun())?;
    }
    if !ledger.insert_link(&link)? {
        let message = format!("{} {} {} already: nothing to link", source.id, item.relation, target.id);
        return Err(Failure::new(Code::Exists, message));
    }
    log(
        ledger,
        call,
        &source.id,
        Operation::Link,
        linked(item.relation, &target.id, &item.label),
    )?;
    match item.relation {
        Relation::Supersedes => supersede(ledger, call, &source.id, &target.id),
        Relation::Answers => answer(ledger, call, &source.id, &target),
        Relation::DerivedFrom if matches!(target.status, Status::Superseded | Status::Retracted) => {
            flag(ledger, call, &source.id, &target, successor.as_deref())
        }
        _ => Ok(Vec::new()),
    }
}

pub fn disconnect(ledger: &mut Ledger<'_>, call: &Call, source: &Node, item: &Item) -> Result<Vec<String>, Failure> {
    let detail = linked(item.relation, &item.id, "");
    let link = ledger
        .links(&source.id)?
        .into_iter()
        .map(|(link, _)| link)
        .find(|link| link.source == source.id && link.target == item.id && link.relation == item.relation)
        .ok_or_else(|| {
            let id = source.id.as_str();
            Failure::new(
                Code::Missing,
                format!("{id} has no link {detail}: hypha show {id} lists its links"),
            )
        })?;
    detach(&link)?;
    ledger.delete_link(&link)?;
    log(ledger, call, &source.id, Operation::Unlink, detail)?;
    if item.relation != Relation::Answers {
        return Ok(Vec::new());
    }
    reopen(ledger, call, &item.id)
}

pub fn mark(
    ledger: &mut Ledger<'_>,
    call: &Call,
    id: &str,
    except: Option<&str>,
    cause: &str,
) -> Result<Option<String>, Failure> {
    let ids = ledger.mark_review(id, except, call.now)?;
    for each in &ids {
        log(ledger, call, each, Operation::Review, cause.to_owned())?;
    }
    Ok(marked(&ids, cause))
}

fn supersede(ledger: &mut Ledger<'_>, call: &Call, source: &str, old: &str) -> Result<Vec<String>, Failure> {
    ledger.set_status(old, Status::Superseded, call.now)?;
    log(ledger, call, old, Operation::Supersede, takes_place(source))?;
    let mut effects = vec![superseded(old, source)];
    effects.extend(mark(ledger, call, old, Some(source), &was_superseded(old, source))?);
    Ok(effects)
}

fn answer(ledger: &mut Ledger<'_>, call: &Call, source: &str, question: &Node) -> Result<Vec<String>, Failure> {
    if question.status != Status::Open {
        return Ok(vec![kept(question)]);
    }
    ledger.set_status(&question.id, Status::Answered, call.now)?;
    log(ledger, call, &question.id, Operation::Status, answered_by(source))?;
    Ok(vec![answered(&question.id)])
}

fn flag(
    ledger: &mut Ledger<'_>,
    call: &Call,
    source: &str,
    target: &Node,
    successor: Option<&str>,
) -> Result<Vec<String>, Failure> {
    let cause = derives(target, successor);
    ledger.set_review(source, true, call.now)?;
    log(ledger, call, source, Operation::Review, cause.clone())?;
    Ok(vec![flagged(source, &cause)])
}

fn reopen(ledger: &mut Ledger<'_>, call: &Call, id: &str) -> Result<Vec<String>, Failure> {
    let question = known(ledger, id)?;
    let links = ledger.links(id)?;
    let answers = links
        .iter()
        .any(|(link, _)| link.relation == Relation::Answers && link.target == id);
    if question.status != Status::Answered || answers {
        return Ok(Vec::new());
    }
    ledger.set_status(id, Status::Open, call.now)?;
    log(ledger, call, id, Operation::Status, unanswered())?;
    Ok(vec![reopened(id)])
}
