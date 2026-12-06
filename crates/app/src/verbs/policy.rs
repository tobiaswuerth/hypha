use hypha_domain::answers::{Code, Failure};
use hypha_domain::policy::{Key, Limit, assignment, named, policy, stale};
use hypha_domain::render::policy::listed;
use hypha_store::Ledger;

use crate::table::{Context, Opening, Parameter, Tail, Verb};

const SET: &str = "set";
const RESET: &str = "reset";

const PARAMETERS: [Parameter; 2] = [
    Parameter::list(SET, "limits to change, each as key=value, like reviews=3"),
    Parameter::list(
        RESET,
        "limits to return to their default, each by its key, like reviews",
    ),
];

pub const POLICY: Verb = Verb {
    name: "policy",
    summary: "Show or change the limits and intervals that this project's scheduler and roles keep",
    agents: false,
    tail: Tail::Without,
    opening: Opening::Find,
    parameters: &PARAMETERS,
    run,
    salvage: None,
};

pub fn store_limit(ledger: &mut Ledger<'_>, key: Key, value: usize) -> Result<(), Failure> {
    let limit = key.limit();
    if value == limit.usual() {
        ledger.unset(&limit.stored())
    } else {
        ledger.set(&limit.stored(), &value.to_string())
    }
}

pub fn drop_stale(ledger: &mut Ledger<'_>) -> Result<(), Failure> {
    for name in stale(&ledger.settings()?) {
        ledger.unset(&name)?;
    }
    Ok(())
}

pub fn run(ledger: &mut Ledger<'_>, context: &Context<'_>) -> Result<String, Failure> {
    let given = &context.call.arguments;
    let changes = given
        .list(SET)
        .iter()
        .map(|text| assignment(text))
        .collect::<Result<Vec<(Key, usize)>, Failure>>()?;
    let resets = given
        .list(RESET)
        .iter()
        .map(|name| named(name))
        .collect::<Result<Vec<Limit>, Failure>>()?;
    let both = changes
        .iter()
        .map(|(key, _)| key.limit())
        .find(|set| resets.iter().any(|limit| limit.key == set.key));
    if let Some(limit) = both {
        let message = format!("--set and --reset both name {}: pass it to one of them", limit.name);
        return Err(Failure::new(Code::Argument, message));
    }
    let written = !changes.is_empty() || !resets.is_empty();
    for (key, value) in changes {
        store_limit(ledger, key, value)?;
    }
    for limit in resets {
        ledger.unset(&limit.stored())?;
    }
    if written {
        drop_stale(ledger)?;
    }
    Ok(listed(&policy(&ledger.settings()?)))
}
