use hypha_domain::answers::{Code, Failure};
use hypha_domain::fields::caller;
use hypha_domain::profiles::{allows, barred};
use hypha_domain::render::delta::recent;
use hypha_domain::render::runs::clock;
use hypha_store::{Ledger, Site, busy, create, find, write};

use crate::checks::checked;
use crate::roles::role_of;
use crate::table::{Context, Opening, Tail, Verb};
use crate::tail::{met, tail};
use crate::{Call, Setting};

pub fn perform(verb: &Verb, call: &Call) -> Result<String, Failure> {
    caller(&call.actor)?;
    let arguments = match admitted(verb, call).and_then(|()| checked(verb, &call.arguments)) {
        Ok(arguments) => arguments,
        Err(refused) => return refuse(call, refused),
    };
    let call = Call {
        arguments,
        ..call.clone()
    };
    let site = opened(verb.opening, &call)?;
    let tailed = tailed(verb, &call);
    let done = write(&site, |ledger| run(verb, ledger, &call, &site, tailed));
    match done {
        Err(failure) if tailed && !busy(&site, &failure) => {
            let delta = write(&site, |ledger| salvaged(verb, ledger, &call, &site))?;
            let message = format!("{}\n{}", failure.message, recent(&delta).trim_end());
            Err(Failure::new(failure.code, message))
        }
        done => done,
    }
}

fn refuse(call: &Call, refused: Failure) -> Result<String, Failure> {
    if call.named || call.session != 0 {
        write(&find(&call.setting.directory)?, |ledger| met(ledger, call))?;
    }
    Err(refused)
}

pub fn admitted(verb: &Verb, call: &Call) -> Result<(), Failure> {
    let Some(name) = call.setting.role.as_deref() else {
        return Ok(());
    };
    let site = find(&call.setting.directory)?;
    let role = role_of(&site, name)?;
    if verb.agents && allows(&role, verb.name) {
        return Ok(());
    }
    Err(barred(&role, verb.name))
}

fn salvaged(verb: &Verb, ledger: &mut Ledger<'_>, call: &Call, site: &Site) -> Result<Vec<String>, Failure> {
    if let Some(salvage) = verb.salvage {
        let context = Context {
            call,
            site,
            delta: None,
        };
        salvage(ledger, &context)?;
    }
    tail(ledger, call)
}

fn run(verb: &Verb, ledger: &mut Ledger<'_>, call: &Call, site: &Site, tailed: bool) -> Result<String, Failure> {
    let inline = tailed && verb.tail == Tail::Inline;
    let delta = if inline { Some(tail(ledger, call)?) } else { None };
    let context = Context {
        call,
        site,
        delta: delta.as_deref(),
    };
    let answer = (verb.run)(ledger, &context)?;
    let time = timed(ledger, call, site)?;
    if tailed && !inline {
        return Ok(answer + &recent(&tail(ledger, call)?) + &time);
    }
    Ok(answer + &time)
}

fn timed(ledger: &Ledger<'_>, call: &Call, site: &Site) -> Result<String, Failure> {
    let live = match call.setting.role {
        Some(_) => ledger.live_job(&call.actor)?,
        None => None,
    };
    let Some(job) = live else {
        return Ok(String::new());
    };
    let role = role_of(site, &job.profile)?;
    Ok(clock(job.started_at, role.minutes, call.now))
}

fn opened(opening: Opening, call: &Call) -> Result<Site, Failure> {
    match opening {
        Opening::Create => create(&call.setting.directory),
        Opening::Find => find(&call.setting.directory),
    }
}

fn tailed(verb: &Verb, call: &Call) -> bool {
    let heard = call.named || call.session != 0 || !verb.agents;
    verb.tail != Tail::Without && heard
}

pub fn outside(setting: &Setting, command: &str) -> Result<(), Failure> {
    let Some(role) = setting.role.as_deref() else {
        return Ok(());
    };
    let message = format!(
        "this is a run of the {role} role, which cannot call hypha {command}: do what your brief says, and end as it \
         says"
    );
    Err(Failure::new(Code::Refused, message))
}
