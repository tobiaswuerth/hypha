use hypha_domain::answers::{Code, Failure};
use hypha_domain::drive::drive;
use hypha_domain::fields::{area, within};
use hypha_domain::planning::{PLAN, widened};
use hypha_domain::policy::policy;
use hypha_domain::profiles::WORK;
use hypha_domain::ranking::{Candidate, live};
use hypha_domain::render::delta::took_over;
use hypha_domain::render::next::{counted, holding, kept, listing, outside, taken};
use hypha_domain::rules::{Seizure, seize};
use hypha_domain::values::{Node, Operation};
use hypha_domain::work::{claimable, unnamed};
use hypha_store::{Grab, Ledger};

use crate::graph::{known, last_checkpoint, log};
use crate::plan::{Wanted, due, plan};
use crate::ready::{candidates, holders_of};
use crate::roles::role_of;
use crate::table::{Context, Opening, Parameter, Tail, Verb};
use crate::verbs::show::displayed;
use crate::{Call, HUMAN};

const PARAMETERS: [Parameter; 4] = [
    Parameter::flag(
        "claim",
        "take the best ready task; when none is ready, take the planning lease and plan what comes next",
    ),
    Parameter::text(
        "task",
        "claim this task, like t-9k2q, or take it over from an agent gone quiet; implies --claim",
    ),
    Parameter::text("area", "only tasks in this area or below it, like topic/subtopic"),
    Parameter::number("count", "how many ready tasks to list: 5 unless given, at most 10"),
];

pub const NEXT: Verb = Verb {
    name: "next",
    summary: "What should I work on next? With --claim, take it",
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
    let place = given.text("area").map(area).transpose()?.unwrap_or_default();
    if let Some(id) = given.text("task") {
        unnamed(call.named, call.session)?;
        return take(ledger, call, id);
    }
    let claim = given.flag("claim");
    if claim {
        unnamed(call.named, call.session)?;
        let held: Vec<Node> = ledger
            .claims(&call.actor)?
            .into_iter()
            .filter(|task| {
                task.claim
                    .as_ref()
                    .is_some_and(|mine| live(mine, call.now) || mine.session == call.session)
            })
            .collect();
        if !held.is_empty() {
            return Ok(holding(&held, call.session, call.now));
        }
    }
    let settings = ledger.settings()?;
    let agents = drive(&settings).agents;
    let policy = widened(policy(&settings), agents);
    let (inside, beyond): (Vec<Candidate>, Vec<Candidate>) = candidates(ledger, &call.actor, call.now, &policy)?
        .into_iter()
        .partition(|candidate| place.is_empty() || within(&candidate.task.area, &place));
    let minutes = role_of(context.site, WORK.name)?.minutes;
    if claim && place.is_empty() && !inside.is_empty() && due(ledger, call)? {
        let asked = Wanted {
            claim,
            ready: inside.len(),
            minutes,
            policy,
            agents,
        };
        return plan(ledger, call, &asked);
    }
    match inside.first() {
        Some(best) if claim => grab(ledger, call, &best.task, false),
        Some(_) => Ok(listing(&inside, &place, counted(given.number("count")), call.now)),
        None if beyond.is_empty() => plan(
            ledger,
            call,
            &Wanted {
                claim,
                ready: 0,
                minutes,
                policy,
                agents,
            },
        ),
        None => Ok(outside(&place, beyond.len())),
    }
}

fn take(ledger: &mut Ledger<'_>, call: &Call, id: &str) -> Result<String, Failure> {
    let task = known(ledger, id)?;
    claimable(&task, &holders_of(ledger, id)?)?;
    let checkpoint = last_checkpoint(ledger, id)?;
    let seizure = seize(&task, &call.actor, call.actor == HUMAN, checkpoint, call.now)?;
    let same = task.claim.as_ref().is_some_and(|mine| mine.session == call.session);
    match seizure {
        Seizure::Own if same => Ok(kept(&task) + &displayed(ledger, task, None, call.now)?),
        Seizure::Lapsed => grab(ledger, call, &task, false),
        Seizure::Own | Seizure::Human | Seizure::Stale => grab(ledger, call, &task, true),
    }
}

fn grab(ledger: &mut Ledger<'_>, call: &Call, task: &Node, force: bool) -> Result<String, Failure> {
    let id = task.id.as_str();
    let grab = Grab {
        task: id,
        owner: &call.actor,
        session: call.session,
        now: call.now,
        until: call.setting.lease_until(call.now),
        force,
    };
    let raced = Failure::new(
        Code::Conflict,
        format!("{id} was claimed by another call meanwhile: run hypha next again"),
    );
    ledger.claim(&grab)?.ok_or(raced)?;
    let from = task.claim.as_ref().map(|claim| claim.owner.as_str());
    log(
        ledger,
        call,
        id,
        Operation::Claim,
        from.map_or_else(String::new, took_over),
    )?;
    ledger.release_lease(PLAN, &call.actor, call.now)?;
    let claimed = known(ledger, id)?;
    Ok(taken(&claimed, from) + &displayed(ledger, claimed, None, call.now)?)
}
