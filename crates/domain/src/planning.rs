use crate::kinds::Kind;
use crate::values::{Change, Lease, Operation};

pub const PLAN: &str = "plan";
pub const PLAN_SECONDS: i64 = 600;
pub const PROMPTING: [Kind; 5] = [Kind::Goal, Kind::Question, Kind::Finding, Kind::Decision, Kind::Hint];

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
        let prompting = added && Kind::of_id(&change.entity).is_some_and(|kind| PROMPTING.contains(&kind));
        prompting || change.operation == Operation::Release
    })
}

#[must_use]
pub fn closed(owner: &str, now: i64, begun: i64, since: &[Change]) -> Lease {
    let own = since.iter().filter(|change| change.actor == owner);
    Lease {
        name: PLAN.to_owned(),
        owner: owner.to_owned(),
        until: now,
        seq: own.map(|change| change.seq).fold(begun, i64::max),
    }
}

#[must_use]
pub fn extended(held: &Lease, now: i64) -> Lease {
    Lease {
        until: now.saturating_add(PLAN_SECONDS),
        ..held.clone()
    }
}
