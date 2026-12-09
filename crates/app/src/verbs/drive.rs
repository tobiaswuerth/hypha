use hypha_domain::answers::{Code, Failure};
use hypha_domain::drive::{
    AGENTS, CHECK_SECONDS, COMMAND, Drive, MODEL, MOST_AGENTS, MOST_CHECK_SECONDS, MOST_RUNS, NO, ON, RUNS, SINCE, YES,
    count, drive, fits, one_line, startable, words,
};
use hypha_domain::planning::PLAN;
use hypha_domain::profiles::briefed;
use hypha_domain::render::drive::driven;
use hypha_store::Ledger;

use crate::defaults::{saved, used};
use crate::roles::fillable;
use crate::table::{Context, Opening, Parameter, Tail, Verb};

const START: &str = "start";
const PAUSE: &str = "pause";
const SECONDS: &str = "check-seconds";
const SAVE_DEFAULT: &str = "save-default";
const USE_DEFAULT: &str = "use-default";

const PARAMETERS: [Parameter; 9] = [
    Parameter::number(AGENTS, "how many agents work at once, 1 unless set"),
    Parameter::number(
        RUNS,
        "how many runs one start may spend before the scheduler pauses, 30 unless set",
    ),
    Parameter::text(
        COMMAND,
        "the command that starts an agent for one job, with {brief} where its harness takes the prompt or {file} for \
         the path of a file that holds it; {model}, {arguments} and {mcp} take the role's model, its further \
         arguments and the path of a file that names the agents' tools",
    ),
    Parameter::text(
        MODEL,
        "the model for {model} in the command, for a role that names none",
    ),
    Parameter::number(
        SECONDS,
        "how long the check of a goal may run before Hypha ends it, 120 unless set",
    ),
    Parameter::flag(
        START,
        "let hypha serve start agents for this project, with a fresh count of runs",
    ),
    Parameter::flag(PAUSE, "start no further agent; those that run finish their job"),
    Parameter::flag(
        USE_DEFAULT,
        "write your default scheduler setup into this project first, over its own; what else this call sets wins",
    ),
    Parameter::flag(
        SAVE_DEFAULT,
        "keep this project's command, model, agents, runs and check seconds as your default, which a new project \
         or one without a command takes up",
    ),
];

pub const DRIVE: Verb = Verb {
    name: "drive",
    summary: "Start or pause this project's agents, and set how many work at once and with which command",
    agents: false,
    tail: Tail::Without,
    opening: Opening::Find,
    parameters: &PARAMETERS,
    run,
    salvage: None,
};

pub fn run(ledger: &mut Ledger<'_>, context: &Context<'_>) -> Result<String, Failure> {
    let call = context.call;
    let given = &call.arguments;
    let (start, pause) = (given.flag(START), given.flag(PAUSE));
    if start && pause {
        return Err(Failure::new(
            Code::Argument,
            "--start and --pause exclude each other: pass one of them",
        ));
    }
    let home = &context.call.setting.home;
    let took = if given.flag(USE_DEFAULT) {
        used(ledger, home)?
    } else {
        String::new()
    };
    let mut wanted = drive(&ledger.settings()?);
    if let Some(agents) = given.number(AGENTS) {
        wanted.agents = count(AGENTS, agents, MOST_AGENTS)?;
        ledger.set(AGENTS, &wanted.agents.to_string())?;
    }
    if let Some(runs) = given.number(RUNS) {
        wanted.runs = count(RUNS, runs, MOST_RUNS)?;
        ledger.set(RUNS, &wanted.runs.to_string())?;
    }
    if let Some(command) = given.text(COMMAND) {
        fits(command.trim())?;
        briefed(&words(command))?;
        command.trim().clone_into(&mut wanted.command);
        ledger.set(COMMAND, &wanted.command)?;
    }
    if let Some(model) = given.text(MODEL) {
        one_line(MODEL, model)?;
        model.trim().clone_into(&mut wanted.model);
        ledger.set(MODEL, &wanted.model)?;
    }
    if let Some(seconds) = given.number(SECONDS) {
        wanted.check_seconds = count(SECONDS, seconds, MOST_CHECK_SECONDS)?;
        ledger.set(CHECK_SECONDS, &wanted.check_seconds.to_string())?;
    }
    if start {
        started(ledger, context, &mut wanted)?;
    }
    if pause {
        wanted.on = false;
        ledger.set(ON, NO)?;
    }
    let kept = if given.flag(SAVE_DEFAULT) {
        saved(ledger, home)?
    } else {
        String::new()
    };
    let spent = ledger.jobs_since(wanted.since)?;
    let notes: String = [took, kept]
        .into_iter()
        .filter(|line| !line.is_empty())
        .map(|line| line + "\n")
        .collect();
    Ok(driven(&wanted, spent) + &notes)
}

fn started(ledger: &mut Ledger<'_>, context: &Context<'_>, wanted: &mut Drive) -> Result<(), Failure> {
    startable(wanted)?;
    fillable(context.site, wanted)?;
    if let Some(lapsed) = ledger.lease(PLAN)?.filter(|held| held.until <= context.call.now) {
        ledger.drop_lease(PLAN, &lapsed.owner)?;
    }
    wanted.on = true;
    wanted.since = context.call.now;
    ledger.set(ON, YES)?;
    ledger.set(SINCE, &wanted.since.to_string())
}
