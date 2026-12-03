use crate::kinds::Kind;
use crate::values::{Change, Lease, Operation};

pub const PLAN: &str = "plan";
pub const PLAN_SECONDS: i64 = 600;
pub const PROMPTING: [Kind; 4] = [Kind::Goal, Kind::Question, Kind::Finding, Kind::Hint];

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Turn {
    Plan(Lease),
    Busy(Lease),
    Idle(Lease),
}

#[must_use]
pub fn turn(lease: Option<&Lease>, actor: &str, now: i64, newest: i64, fresh: bool) -> Turn {
    let taken = Lease {
        name: PLAN.to_owned(),
        owner: actor.to_owned(),
        until: now.saturating_add(PLAN_SECONDS),
        seq: newest,
    };
    match lease {
        None => Turn::Plan(taken),
        Some(held) if held.until > now && held.owner == actor => Turn::Plan(Lease { seq: held.seq, ..taken }),
        Some(held) if held.until > now => Turn::Busy(held.clone()),
        Some(_) if fresh => Turn::Plan(taken),
        Some(held) => Turn::Idle(held.clone()),
    }
}

#[must_use]
pub fn abandoned(round: &Lease, since: &[Change]) -> bool {
    !since.iter().any(|change| change.actor == round.owner)
}

#[must_use]
pub fn fresh(changes: &[Change]) -> bool {
    changes.iter().any(|change| {
        let added = matches!(change.operation, Operation::Add | Operation::Hint);
        added && Kind::of_id(&change.entity).is_some_and(|kind| PROMPTING.contains(&kind))
    })
}
