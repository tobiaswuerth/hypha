use hypha_domain::answers::Failure;
use hypha_domain::drive::{Drive, agent_name, drive, startable, words};
use hypha_domain::jobs::{Yield, ending, judges, of_plan, of_review, of_task, of_tidy};
use hypha_domain::planning::{PLAN, closed as rounded_off, widened};
use hypha_domain::policy::{Policy, policy};
use hypha_domain::profiles::{Occasion, Profile, TIDY, WORK, brief, briefed, filled, fitting, tools_file};
use hypha_domain::ranking::live;
use hypha_domain::render::jobs::{assigned, idle, planned, reviewed, settled, silent, taken_back, tidied, traced};
use hypha_domain::render::runs::deadline;
use hypha_domain::render::tidy::matter as tidy_matter;
use hypha_domain::tidy::{Mess, tidies};
use hypha_domain::values::{Job, Node, Operation};
use hypha_store::{Ledger, Site, Trace, drop_brief, find, keep_brief, keep_tools, open_trace, read, write};

use crate::graph::known;
use crate::lost::release;
use crate::overview::introduced;
use crate::ready::candidates;
use crate::review::{matter, pending};
use crate::roles::{fillable, filling, role_of};
use crate::runs::{Process, Watch, attach, begin, finish, unwatched, watch};
use crate::table::Context;
use crate::tidy::{crowded_wanted, wanted as tidy_wanted};
use crate::verbs::next::NEXT;
use crate::{Arguments, Call, Setting};

struct Assignment {
    profile: &'static Profile,
    node: Option<Node>,
    seq: i64,
    job: Job,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Order {
    pub name: String,
    pub task: Option<String>,
    pub command: Vec<String>,
    pub hypha: String,
    pub entropy: u64,
}

pub fn work<P: Process>(setting: &Setting, order: &Order, process: &P) -> Result<String, Failure> {
    let name = order.name.as_str();
    agent_name(name)?;
    let site = find(&setting.directory)?;
    let (mut driving, rules) = read(&site, |ledger| {
        let settings = ledger.settings()?;
        let driving = drive(&settings);
        let rules = widened(policy(&settings), driving.agents);
        Ok((driving, rules))
    })?;
    if !order.command.is_empty() {
        driving.command = order.command.join(" ");
    }
    let command = if order.command.is_empty() {
        words(&driving.command)
    } else {
        order.command.clone()
    };
    startable(&driving)?;
    briefed(&command)?;
    fillable(&site, &driving)?;
    let started = begin(setting, name, &driving.command, process.now())?;
    let worker = Setting {
        agent: Some(name.to_owned()),
        role: None,
        ..setting.clone()
    };
    let shift = Shift {
        site: &site,
        worker: &worker,
        order,
        driving: &driving,
        policy: &rules,
        command: &command,
    };
    let outcome = shift.run(process, &started);
    finish(setting, name)?;
    outcome
}

struct Shift<'a> {
    site: &'a Site,
    worker: &'a Setting,
    order: &'a Order,
    driving: &'a Drive,
    policy: &'a Policy,
    command: &'a [String],
}

impl Shift<'_> {
    fn run<P: Process>(&self, process: &P, started: &str) -> Result<String, Failure> {
        let (site, name) = (self.site, self.order.name.as_str());
        let begun_at = process.now();
        let claiming = Setting {
            run_end: Some(deadline(begun_at, role_of(site, WORK.name)?.minutes)),
            ..self.worker.clone()
        };
        let call = Call::new(claiming, begun_at, self.order.entropy, Arguments::default());
        let task = self.order.task.as_deref();
        let (matter, assignment) = write(site, |ledger| assign(ledger, site, &call, task))?;
        let Some(assignment) = assignment else {
            return Ok(idle(name, &matter));
        };
        let taken = assigned(name, assignment.profile, assignment.node.as_ref());
        let ended = self.launched(&assignment, &matter).and_then(|(argv, trace, minutes)| {
            process.say(&format!(
                "{started}{taken}{}",
                traced(&trace.path.display().to_string())
            ));
            let ends = deadline(assignment.job.started_at, minutes);
            let mut child = process
                .start(name, assignment.profile.name, ends, &argv, trace)
                .map_err(unwatched)?;
            attach(self.worker, name, process.id(&child))?;
            let running = Setting {
                run_end: Some(ends),
                ..self.worker.clone()
            };
            let watched = Watch {
                setting: &running,
                name,
                started_at: assignment.job.started_at,
                minutes,
            };
            watch(&watched, &mut child, process)
        });
        let how = ended
            .as_ref()
            .map_or_else(|failure| failure.message.clone(), Clone::clone);
        let after = Call::new(
            self.worker.clone(),
            process.now(),
            self.order.entropy,
            Arguments::default(),
        );
        let silent =
            read(site, |ledger| ledger.agent(name))?.is_none_or(|agent| agent.last_at < assignment.job.started_at);
        let settled = settle(site, &after, &assignment, &how, silent)?;
        drop_brief(site, name)?;
        ended.map(|how| how + &settled)
    }

    fn launched(&self, assignment: &Assignment, matter: &str) -> Result<(Vec<String>, Trace, u32), Failure> {
        let (site, name) = (self.site, self.order.name.as_str());
        let role = role_of(site, assignment.profile.name)?;
        let about = read(site, |ledger| introduced(ledger, assignment.job.started_at))?;
        let matter = about.map_or_else(|| matter.to_owned(), |entry| format!("{}\n{entry}", matter.trim_end()));
        let text = brief(&role, self.policy, name, &matter);
        let file = keep_brief(site, name, &text)?.display().to_string();
        let ends = deadline(assignment.job.started_at, role.minutes);
        let tools = tools_file(&self.order.hypha, name, role.profile.name, ends);
        let tools = keep_tools(site, name, &tools)?.display().to_string();
        let argv = filled(self.command, &filling(&role, self.driving, &text, &file, &tools))?;
        Ok((argv, open_trace(site, assignment.job.n)?, role.minutes))
    }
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
    let seq = ledger.newest()?;
    let rules = policy(&ledger.settings()?);
    if wanted.is_none()
        && let Some(mess) = crowded_wanted(ledger, call, &rules)?
    {
        return tidy_run(ledger, call, &mess, seq);
    }
    if wanted.is_none()
        && !productive(ledger, call, &rules)?
        && let Some(found) = pending(ledger, call.now, &rules)?
    {
        let shown = matter(ledger, &found, call.now)?;
        let assignment = begun(ledger, call, Occasion::Review, Some(found.task), seq)?;
        return Ok((shown, Some(assignment)));
    }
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
    let matter = (NEXT.run)(ledger, &context)?;
    let task = ledger
        .claims(&call.actor)?
        .into_iter()
        .find(|held| wanted.as_ref().is_none_or(|id| *id == held.id));
    let plans = ledger
        .lease(PLAN)?
        .is_some_and(|held| held.owner == call.actor && held.until > call.now);
    let occasion = match (&task, plans) {
        (Some(_), _) => Occasion::Task,
        (None, true) => Occasion::Plan,
        (None, false) => return tidying(ledger, call, matter, seq, &rules),
    };
    let assignment = begun(ledger, call, occasion, task, seq)?;
    Ok((matter, Some(assignment)))
}

fn productive(ledger: &Ledger<'_>, call: &Call, rules: &Policy) -> Result<bool, Failure> {
    Ok(!candidates(ledger, &call.actor, call.now, rules)?.is_empty())
}

fn tidying(
    ledger: &mut Ledger<'_>,
    call: &Call,
    matter: String,
    seq: i64,
    rules: &Policy,
) -> Result<(String, Option<Assignment>), Failure> {
    let Some(mess) = tidy_wanted(ledger, call, rules)? else {
        return Ok((matter, None));
    };
    tidy_run(ledger, call, &mess, seq)
}

fn tidy_run(
    ledger: &mut Ledger<'_>,
    call: &Call,
    mess: &Mess,
    seq: i64,
) -> Result<(String, Option<Assignment>), Failure> {
    let assignment = begun(ledger, call, Occasion::Tidy, None, seq)?;
    if mess.project.is_some() {
        ledger.mark_overview(assignment.job.n)?;
    }
    Ok((tidy_matter(mess), Some(assignment)))
}

fn begun(
    ledger: &mut Ledger<'_>,
    call: &Call,
    occasion: Occasion,
    node: Option<Node>,
    seq: i64,
) -> Result<Assignment, Failure> {
    let profile = fitting(occasion);
    let task = node.as_ref().map_or("", |node| node.id.as_str());
    let mut job = Job::new(&call.actor, profile.name, task, call.now);
    job.n = ledger.start_job(&job)?;
    Ok(Assignment {
        profile,
        node,
        seq,
        job,
    })
}

fn settle(site: &Site, call: &Call, assignment: &Assignment, how: &str, silent: bool) -> Result<String, Failure> {
    let name = call.actor.as_str();
    let reclaimed = read(site, |ledger| ledger.numbered_job(assignment.job.n))?.is_none_or(|job| job.ended_at > 0);
    if reclaimed {
        return Ok(taken_back(name));
    }
    let profile = assignment.profile.name;
    let (yielded, said) = match (&assignment.node, silent) {
        (Some(task), _) if profile == WORK.name => handed(site, call, &task.id, how, silent)?,
        (_, true) => write(site, |ledger| hushed(ledger, call))?,
        (Some(_), false) => write(site, |ledger| checked(ledger, call, assignment.seq))?,
        (None, false) if profile == TIDY.name => write(site, |ledger| cleared(ledger, call, assignment.seq))?,
        (None, false) => write(site, |ledger| rounded(ledger, call, assignment.seq))?,
    };
    write(site, |ledger| closed(ledger, call, assignment, how, yielded))?;
    Ok(said)
}

fn hushed(ledger: &mut Ledger<'_>, call: &Call) -> Result<(Yield, String), Failure> {
    ledger.drop_lease(PLAN, &call.actor)?;
    Ok((Yield::Silent, silent(&call.actor)))
}

fn handed(site: &Site, call: &Call, id: &str, how: &str, silent: bool) -> Result<(Yield, String), Failure> {
    let name = call.actor.as_str();
    let now = read(site, |ledger| known(ledger, id))?;
    let held = now.claim.as_ref().is_some_and(|claim| claim.owner == name);
    if held {
        release(site, call, id, how)?;
    }
    let yielded = if silent { Yield::Silent } else { of_task(&now, held) };
    Ok((yielded, settled(name, id, yielded)))
}

fn checked(ledger: &mut Ledger<'_>, call: &Call, seq: i64) -> Result<(Yield, String), Failure> {
    let name = call.actor.as_str();
    let since = ledger.changes(seq)?;
    let settled = since
        .iter()
        .filter(|change| change.actor == name && judges(change.operation))
        .count();
    Ok((of_review(settled), reviewed(name, settled)))
}

fn cleared(ledger: &mut Ledger<'_>, call: &Call, seq: i64) -> Result<(Yield, String), Failure> {
    let name = call.actor.as_str();
    let since = ledger.changes(seq)?;
    let retired = since
        .iter()
        .filter(|change| change.actor == name && tidies(change))
        .count();
    Ok((of_tidy(retired), tidied(name, retired)))
}

fn rounded(ledger: &mut Ledger<'_>, call: &Call, seq: i64) -> Result<(Yield, String), Failure> {
    let name = call.actor.as_str();
    let since = ledger.changes(seq)?;
    let did = |operation: Operation| {
        since
            .iter()
            .filter(|change| change.actor == name && change.operation == operation)
            .count()
    };
    let (added, moved) = (did(Operation::Add), did(Operation::Status));
    let round = rounded_off(name, call.now, seq, &since);
    ledger.take_lease(&round, call.now)?;
    Ok((of_plan(added + moved), planned(name, added, moved)))
}

fn closed(
    ledger: &mut Ledger<'_>,
    call: &Call,
    assignment: &Assignment,
    how: &str,
    yielded: Yield,
) -> Result<(), Failure> {
    let ended = Job {
        ended_at: call.now,
        ending: ending(how),
        result: yielded.name().to_owned(),
        ..assignment.job.clone()
    };
    ledger.end_job(&ended)?;
    Ok(())
}
