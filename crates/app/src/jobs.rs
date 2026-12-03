use hypha_domain::answers::Failure;
use hypha_domain::jobs::{Yield, asks, ending, fruitless, of_plan, of_task};
use hypha_domain::kinds::Kind;
use hypha_domain::launch::agent_name;
use hypha_domain::planning::PLAN;
use hypha_domain::profiles::{Profile, brief, briefed, filled, fitting};
use hypha_domain::ranking::live;
use hypha_domain::relations::{Item, Relation};
use hypha_domain::render::jobs::{REMAINING, STUCK, assigned, idle, planned, settled, stuck_title, unfinished, waits};
use hypha_domain::values::{Job, Node, Operation};
use hypha_store::{Ledger, Site, drop_brief, find, keep_brief, read, write};

use crate::graph::{create, known};
use crate::links::connect;
use crate::renew::hand_back;
use crate::runs::{Process, begin, finish, unwatched, watch};
use crate::table::Context;
use crate::verbs::conclude::CONCLUDE;
use crate::verbs::next::NEXT;
use crate::{Arguments, Call, HUMAN, Setting, perform};

struct Assignment {
    profile: &'static Profile,
    task: Option<Node>,
    seq: i64,
    job: Job,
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
    let Some(profile) = fitting(task.is_some(), plans) else {
        return Ok((matter, None));
    };
    let mut job = Job {
        n: 0,
        name: call.actor.clone(),
        profile: profile.name.to_owned(),
        node: task.as_ref().map_or_else(String::new, |task| task.id.clone()),
        started_at: call.now,
        ended_at: 0,
        ending: String::new(),
        result: String::new(),
    };
    job.n = ledger.start_job(&job)?;
    let assignment = Assignment {
        profile,
        task,
        seq,
        job,
    };
    Ok((matter, Some(assignment)))
}

fn settle(site: &Site, call: &Call, assignment: &Assignment, how: &str) -> Result<String, Failure> {
    let (yielded, said) = match &assignment.task {
        Some(task) => handed(site, call, &task.id, how)?,
        None => write(site, |ledger| rounded(ledger, call, assignment.seq))?,
    };
    let asked = write(site, |ledger| closed(ledger, call, assignment, how, yielded))?;
    Ok(said + &asked)
}

fn handed(site: &Site, call: &Call, id: &str, how: &str) -> Result<(Yield, String), Failure> {
    let name = call.actor.as_str();
    let now = read(site, |ledger| known(ledger, id))?;
    let held = now.claim.as_ref().is_some_and(|claim| claim.owner == name);
    if held {
        let arguments = Arguments::default()
            .with("task", id)
            .with("release", true)
            .with("remaining", REMAINING)
            .with("uncertain", unfinished(how));
        let release = Call {
            arguments,
            ..call.clone()
        };
        perform(&CONCLUDE, &release)?;
    }
    let yielded = of_task(&now, held);
    Ok((yielded, settled(name, id, yielded)))
}

fn rounded(ledger: &mut Ledger<'_>, call: &Call, seq: i64) -> Result<(Yield, String), Failure> {
    let name = call.actor.as_str();
    let since = ledger.changes(seq)?;
    let added = since
        .iter()
        .filter(|change| change.actor == name && change.operation == Operation::Add)
        .count();
    hand_back(ledger, name, call.now)?;
    Ok((of_plan(added), planned(name, added)))
}

fn closed(
    ledger: &mut Ledger<'_>,
    call: &Call,
    assignment: &Assignment,
    how: &str,
    yielded: Yield,
) -> Result<String, Failure> {
    let ended = Job {
        ended_at: call.now,
        ending: ending(how),
        result: yielded.name().to_owned(),
        ..assignment.job.clone()
    };
    ledger.end_job(&ended)?;
    let Some(task) = assignment.task.as_ref().filter(|_| yielded == Yield::Nothing) else {
        return Ok(String::new());
    };
    let runs = fruitless(&ledger.jobs_of(&task.id)?, &task.id);
    if !asks(runs) {
        return Ok(String::new());
    }
    let draft = Node {
        recipient: HUMAN.to_owned(),
        body: STUCK.to_owned(),
        area: task.area.clone(),
        ..Node::new("", Kind::Question, &stuck_title(&task.id, runs))
    };
    let question = create(ledger, call, &draft, Operation::Add, 0)?;
    connect(ledger, call, &question, &Item::new(Relation::Blocks, &task.id))?;
    Ok(waits(&task.id, &question.id))
}
