use crate::ago::{since, span};
use crate::answers::{Code, Failure};
use crate::audit::OWN_TEST;
use crate::fields::Field;
use crate::kinds::Kind;
use crate::ranking::{GRACE_SECONDS, STALE_SECONDS, live, stale};
use crate::render::show::content;
use crate::statuses::{Status, moved};
use crate::values::Node;

pub const MOST_SIMILAR: usize = 3;
pub const WITHDRAWN: [Status; 4] = [Status::Dropped, Status::Superseded, Status::Retracted, Status::Expired];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Seizure {
    Own,
    Lapsed,
    Human,
    Stale,
}

pub fn versioned(node: &Node, version: Option<i64>, fields: &[Field]) -> Result<(), Failure> {
    let (id, current) = (node.id.as_str(), node.version);
    let names: Vec<&str> = fields
        .iter()
        .filter(|field| field.content())
        .map(|field| field.name())
        .collect();
    match version {
        Some(given) if given != current => {
            let why = if given > current {
                format!("{id} has no v{given} yet, it is at v{current}:")
            } else {
                format!("{id} is at v{current}, not v{given}: it changed since you read it;")
            };
            Err(Failure::new(
                Code::Conflict,
                format!(
                    "{why} read it below, then retry with --version {current}\n{}",
                    content(node)
                ),
            ))
        }
        None if !names.is_empty() => Err(argument(format!(
            "changing the {} of {id} needs --version: run hypha show {id} and pass the version it shows",
            names.join(" and ")
        ))),
        _ => Ok(()),
    }
}

pub fn companions(to: Option<Status>, reason: Option<&str>, test: Option<&str>) -> Result<(), Failure> {
    if test.is_some() && to != Some(Status::Verified) {
        return Err(argument(
            "--test names the test that verifies a finding: pass it with --status verified".to_owned(),
        ));
    }
    if reason.is_some() && to.is_none() {
        return Err(argument(
            "--reason says why the status changes: pass it with --status".to_owned(),
        ));
    }
    Ok(())
}

#[must_use]
pub fn moved_for(from: Status, to: Status, reason: Option<&str>) -> String {
    match given(reason) {
        Some(reason) => format!("{}: {reason}", moved(from, to)),
        None => moved(from, to),
    }
}

fn given(reason: Option<&str>) -> Option<&str> {
    reason.map(str::trim).filter(|reason| !reason.is_empty())
}

pub fn verification(node: &Node, actor: &str, test: Option<&str>) -> Result<String, Failure> {
    let own = node.author == actor;
    match test.map(str::trim) {
        Some("") => Err(argument(
            "--test needs the name of the test that checks the finding, like --test parse_spans".to_owned(),
        )),
        Some(name) if own => Ok(format!("{OWN_TEST} {name}")),
        Some(name) => Ok(format!("test {name}")),
        None if own => Err(refused(format!(
            "{} is your own finding: another agent verifies it, or name the test that checks it with --test <name>",
            node.id
        ))),
        None => Ok(String::new()),
    }
}

pub fn retraction(node: &Node, reason: Option<&str>) -> Result<String, Failure> {
    match given(reason) {
        Some(reason) => Ok(format!("{}: {reason}", moved(node.status, Status::Retracted))),
        None => Err(argument(format!(
            "retracting {} needs --reason: say why it no longer holds",
            node.id
        ))),
    }
}

pub fn seize(task: &Node, actor: &str, human: bool, checkpoint: Option<i64>, now: i64) -> Result<Seizure, Failure> {
    let Some(claim) = task.claim.as_ref() else {
        return Ok(Seizure::Lapsed);
    };
    if claim.owner == actor {
        return Ok(Seizure::Own);
    }
    if !live(claim, now) {
        return Ok(Seizure::Lapsed);
    }
    if human {
        return Ok(Seizure::Human);
    }
    if stale(claim, checkpoint, now) {
        return Ok(Seizure::Stale);
    }
    let activity = match checkpoint {
        Some(at) => format!("last checkpoint {}", since(at, now)),
        None => "no checkpoint yet".to_owned(),
    };
    let owner = claim.owner.as_str();
    let lapse = claim.lease_until.saturating_add(GRACE_SECONDS).saturating_sub(now);
    Err(refused(format!(
        "{} is held by {owner}, claimed {}, {activity}: only {owner} or the human frees it or takes it over, or \
         anyone once its lease and {} of grace run out (in {}) or it went {} without a checkpoint; ask {owner} with \
         hypha add question \"<question>\" --to {owner}",
        task.id,
        since(claim.taken_at, now),
        span(GRACE_SECONDS),
        span(lapse),
        span(STALE_SECONDS)
    )))
}

pub fn alike(kind: Kind, found: Vec<(Node, bool)>, skip: &[String], distinct: bool) -> Result<Vec<Node>, Failure> {
    if kind == Kind::Summary {
        return Ok(Vec::new());
    }
    let kept: Vec<(Node, bool)> = found
        .into_iter()
        .filter(|(node, _)| !WITHDRAWN.contains(&node.status) && !skip.contains(&node.id))
        .collect();
    if let Some((node, _)) = kept.iter().find(|(_, strong)| *strong && !distinct) {
        let id = node.id.as_str();
        return Err(Failure::new(
            Code::Similar,
            format!(
                "not added: {id} \"{}\" is similar: update or link {id}, or add again with --distinct",
                node.title
            ),
        ));
    }
    Ok(kept.into_iter().take(MOST_SIMILAR).map(|(node, _)| node).collect())
}

fn argument(message: String) -> Failure {
    Failure::new(Code::Argument, message)
}

fn refused(message: String) -> Failure {
    Failure::new(Code::Refused, message)
}
