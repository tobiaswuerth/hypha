use hypha_domain::answers::Failure;
use hypha_domain::launch::agent_name;
use hypha_domain::planning::PLAN;
use hypha_domain::profiles::{Profile, brief, briefed, filled, fitting};
use hypha_domain::ranking::live;
use hypha_domain::render::jobs::{REMAINING, assigned, idle, left, planned, settled, unfinished};
use hypha_domain::values::{Node, Operation};
use hypha_store::{Ledger, Site, drop_brief, find, keep_brief, read, write};

use crate::graph::known;
use crate::renew::hand_back;
use crate::runs::{Process, begin, finish, unwatched, watch};
use crate::table::Context;
use crate::verbs::conclude::CONCLUDE;
use crate::verbs::next::NEXT;
use crate::{Arguments, Call, Setting, perform};

struct Assignment {
    profile: &'static Profile,
    task: Option<Node>,
    seq: i64,
}

pub fn work<P: Process>(
    setting: &Setting,
    name: &str,
    task: Option<&str>,
    command: &[String],
    process: &P,
    entropy: u64,
) -> Result<String, Failure> {
    agent_name(name)?;
    briefed(command)?;
    let started = begin(setting, name, &command.join(" "), process.now())?;
    let worker = Setting {
        agent: Some(name.to_owned()),
        ..setting.clone()
    };
    let outcome = shift(&worker, name, task, command, process, entropy, &started);
    finish(setting, name)?;
    outcome
}

fn shift<P: Process>(
    worker: &Setting,
    name: &str,
    task: Option<&str>,
    command: &[String],
    process: &P,
    entropy: u64,
    started: &str,
) -> Result<String, Failure> {
    let site = find(&worker.directory)?;
    let call = Call::new(worker.clone(), process.now(), entropy, Arguments::default());
    let (matter, assignment) = write(&site, |ledger| assign(ledger, &site, &call, task))?;
    let Some(assignment) = assignment else {
        return Ok(idle(name, &matter));
    };
    let text = brief(assignment.profile, name, &matter);
    let file = keep_brief(&site, name, &text)?;
    let taken = assigned(name, assignment.profile, assignment.task.as_ref());
    process.say(&format!("{started}{taken}"));
    let argv = filled(command, &text, &file.display().to_string());
    let ended = process
        .start(name, &argv)
        .map_err(unwatched)
        .and_then(|mut child| watch(worker, name, &mut child, process));
    let how = ended
        .as_ref()
        .map_or_else(|failure| failure.message.clone(), Clone::clone);
    let after = Call::new(worker.clone(), process.now(), entropy, Arguments::default());
    let settled = settle(&site, &after, &assignment, &how)?;
    drop_brief(&site, name)?;
    ended.map(|how| how + &settled)
}

fn assign(
    ledger: &mut Ledger<'_>,
    site: &Site,
    call: &Call,
    task: Option<&str>,
) -> Result<(String, Option<Assignment>), Failure> {
    let held = ledger
        .claims(&call.actor)?
        .into_iter()
        .find(|held| held.claim.as_ref().is_some_and(|mine| live(mine, call.now)));
    let wanted = task.map(str::to_owned).or(held.map(|held| held.id));
    let arguments = match &wanted {
        Some(id) => Arguments::default().with("task", id.as_str()),
        None => Arguments::default().with("claim", true),
    };
    let asking = Call {
        arguments,
        ..call.clone()
    };
    let context = Context {
        call: &asking,
        site,
        delta: None,
    };
    let seq = ledger.newest()?;
    let matter = (NEXT.run)(ledger, &context)?;
    let task = ledger
        .claims(&call.actor)?
        .into_iter()
        .find(|held| wanted.as_ref().is_none_or(|id| *id == held.id));
    let plans = ledger
        .lease(PLAN)?
        .is_some_and(|held| held.owner == call.actor && held.until > call.now);
    let assignment = fitting(task.is_some(), plans).map(|profile| Assignment { profile, task, seq });
    Ok((matter, assignment))
}

fn settle(site: &Site, call: &Call, assignment: &Assignment, how: &str) -> Result<String, Failure> {
    let name = call.actor.as_str();
    let Some(task) = &assignment.task else {
        return write(site, |ledger| {
            let since = ledger.changes(assignment.seq)?;
            let added = since
                .iter()
                .filter(|change| change.actor == name && change.operation == Operation::Add)
                .count();
            hand_back(ledger, name, call.now)?;
            Ok(planned(name, added))
        });
    };
    let now = read(site, |ledger| known(ledger, &task.id))?;
    if now.claim.as_ref().is_none_or(|claim| claim.owner != name) {
        return Ok(settled(name, &now));
    }
    let arguments = Arguments::default()
        .with("task", task.id.as_str())
        .with("release", true)
        .with("remaining", REMAINING)
        .with("uncertain", unfinished(how));
    let release = Call {
        arguments,
        ..call.clone()
    };
    perform(&CONCLUDE, &release)?;
    Ok(left(name, &task.id))
}
