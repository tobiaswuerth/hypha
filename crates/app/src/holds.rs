use std::collections::BTreeSet;

use hypha_domain::answers::Failure;
use hypha_domain::kinds::Kind;
use hypha_domain::policy::Policy;
use hypha_domain::relations::Relation;
use hypha_domain::render::runs::LOST_AFTER_SECONDS;
use hypha_domain::schedule::{QuietRuns, holding, holds, planning_hold};
use hypha_domain::statuses::Status;
use hypha_store::{Ledger, find, read};

use crate::graph::of_kind;
use crate::plan::round;
use crate::states::states;
use crate::{Arguments, Call, Setting};

pub fn held(setting: &Setting, now: i64, policy: &Policy) -> Result<Vec<String>, Failure> {
    let site = find(&setting.directory)?;
    read(&site, |ledger| {
        let goals: BTreeSet<String> = ledger
            .nodes(&of_kind(Kind::Goal, Some(Status::Open)))?
            .into_iter()
            .map(|goal| goal.id)
            .collect();
        let parts: BTreeSet<String> = ledger
            .links_by(Relation::PartOf)?
            .into_iter()
            .filter(|link| goals.contains(&link.target))
            .map(|link| link.source)
            .collect();
        let states = states(ledger, now, policy)?;
        let quiet = quiet(ledger, now)?;
        let tasks = parts
            .iter()
            .filter_map(|id| states.get(id).and_then(|state| holds(id, state, &quiet)))
            .collect();
        let call = Call::new(setting.clone(), now, 0, Arguments::default());
        Ok(holding(
            tasks,
            planning_hold(&round(ledger, &call, policy)?, now, &quiet),
        ))
    })
}

fn quiet(ledger: &Ledger<'_>, now: i64) -> Result<QuietRuns, Failure> {
    Ok(ledger
        .lapsed_runs(now)?
        .into_iter()
        .map(|run| (run.name, (run.until + LOST_AFTER_SECONDS + 1 - now).max(0)))
        .collect())
}
