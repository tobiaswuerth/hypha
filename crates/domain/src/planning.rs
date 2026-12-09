use crate::answers::{Code, Failure};
use crate::jobs::Yield;
use crate::kinds::Kind;
use crate::policy::Policy;
use crate::profiles::{PLAN as PLANNER, Profile};
use crate::statuses::Status;
use crate::values::{Change, EVERYONE, HUMAN, Job, Lease, Node, Operation};

pub const PLAN: &str = "plan";
pub const PROMPTING: [Kind; 5] = [Kind::Goal, Kind::Question, Kind::Finding, Kind::Decision, Kind::Hint];
pub const STIRRING: [Kind; 4] = [Kind::Goal, Kind::Question, Kind::Decision, Kind::Hint];
pub const GIVE_BACK: &str = "HYPHA_AGENT=human hypha conclude gives it back";
pub const GIVEN_BACK: &str =
    "planning turn given back: the scheduler, or the next hypha next --claim, plans on from here
";

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Turn {
    Plan(Lease),
    Busy(Lease),
    Idle(Lease),
}

#[must_use]
pub fn turn(lease: Option<&Lease>, actor: &str, now: i64, newest: i64, fresh: bool, seconds: i64) -> Turn {
    let taken = Lease {
        name: PLAN.to_owned(),
        owner: actor.to_owned(),
        until: now.saturating_add(seconds),
        seq: newest,
    };
    match onlooked(lease, now, fresh) {
        Some(Turn::Busy(held)) if held.owner == actor => Turn::Plan(Lease { seq: held.seq, ..taken }),
        Some(seen) => seen,
        None => Turn::Plan(taken),
    }
}

#[must_use]
pub fn onlooked(lease: Option<&Lease>, now: i64, fresh: bool) -> Option<Turn> {
    match lease {
        Some(held) if held.until > now => Some(Turn::Busy(held.clone())),
        Some(held) if !fresh => Some(Turn::Idle(held.clone())),
        _ => None,
    }
}

#[must_use]
pub fn abandoned(round: &Lease, since: &[Change]) -> bool {
    !since.iter().any(|change| change.actor == round.owner)
}

fn prompted(changes: &[Change], kinds: &[Kind]) -> bool {
    changes.iter().any(|change| {
        let added = matches!(change.operation, Operation::Add | Operation::Hint);
        let prompting = added && Kind::of_id(&change.entity).is_some_and(|kind| kinds.contains(&kind));
        prompting || change.operation == Operation::Release
    })
}

#[must_use]
pub fn fresh(changes: &[Change]) -> bool {
    prompted(changes, &PROMPTING)
}

#[must_use]
pub fn stirred(changes: &[Change]) -> bool {
    prompted(changes, &STIRRING)
}

#[must_use]
pub fn heeded(rounds: &[Job], since: &[Change], weighty: bool) -> bool {
    let last = rounds
        .iter()
        .filter(|round| round.profile == PLANNER.name && round.ended_at > 0)
        .max_by_key(|round| round.n);
    match last.map(|round| round.result.as_str()) {
        Some(result) if result == Yield::Planned.name() => true,
        Some(result) if result == Yield::Unplanned.name() => weighty || stirred(since),
        _ => weighty || fresh(since),
    }
}

#[must_use]
pub fn owed(changed: i64, seen: i64, rounds: &[Job]) -> bool {
    changed > seen || rounds_since(changed, rounds) == 1
}

#[must_use]
pub fn widened(policy: Policy, agents: usize) -> Policy {
    Policy {
        tasks: policy.tasks.max(agents),
        ..policy
    }
}

#[must_use]
pub fn closed(owner: &str, now: i64, begun: i64, since: &[Change]) -> Lease {
    let mut ordered: Vec<&Change> = since.iter().collect();
    ordered.sort_by_key(|change| change.seq);
    let seen = ordered
        .into_iter()
        .take_while(|change| change.actor == owner)
        .map(|change| change.seq)
        .fold(begun, i64::max);
    Lease {
        name: PLAN.to_owned(),
        owner: owner.to_owned(),
        until: now,
        seq: seen,
    }
}

fn planned(round: &Job) -> bool {
    round.profile == PLANNER.name
        && round.ended_at > 0
        && [Yield::Planned, Yield::Unplanned]
            .iter()
            .any(|yielded| round.result == yielded.name())
}

#[must_use]
pub fn rounds_since(seq: i64, rounds: &[Job]) -> usize {
    rounds
        .iter()
        .filter(|round| planned(round) && round.started_seq >= seq)
        .count()
}

#[must_use]
pub fn heard(answer: &Node, rounds: &[Job], lease: Option<&Lease>) -> bool {
    if rounds.iter().any(|round| round.profile == PLANNER.name) {
        return rounds_since(answer.created_seq, rounds) > 0;
    }
    lease.is_some_and(|held| held.seq >= answer.created_seq)
}

#[must_use]
pub fn undecided(questions: &[Node], rounds: &[Job], lease: Option<&Lease>) -> bool {
    questions.iter().any(|question| {
        let asks_the_human = [HUMAN, EVERYONE].contains(&question.recipient.as_str());
        question.status == Status::Open && asks_the_human && !heard(question, rounds, lease)
    })
}

#[must_use]
pub fn extended(held: &Lease, now: i64, seconds: i64) -> Lease {
    Lease {
        until: now.saturating_add(seconds),
        ..held.clone()
    }
}

pub fn bare(given: bool) -> Result<(), Failure> {
    if !given {
        return Ok(());
    }
    let message = "you hold the planning turn, not a task: end it with hypha conclude and nothing else, after you record \
                   what you found with hypha add finding";
    Err(Failure::new(Code::Refused, message.to_owned()))
}

pub fn sourced(profile: &Profile, parent: Option<Kind>, from: &[String]) -> Result<(), Failure> {
    if !profile.adds || !from.is_empty() || parent == Some(Kind::Task) {
        return Ok(());
    }
    let message = "say where this task comes from: --from names the findings and tasks it follows from, several when \
                   several did, or the goal when it follows from nothing done yet";
    Err(Failure::new(Code::Argument, message.to_owned()))
}

pub fn room(profile: &Profile, added: usize, most: usize) -> Result<(), Failure> {
    if profile.adds && added < most {
        return Ok(());
    }
    let message = if profile.adds {
        format!(
            "this {} run added {} tasks, the most one run adds: stop here, and the next round plans on from their \
             results",
            profile.name, most
        )
    } else {
        format!(
            "a {} run adds no tasks: if your task is too big, end with hypha conclude --release --remaining \"<its \
             parts>\", and the planner splits it",
            profile.name
        )
    };
    Err(Failure::new(Code::Refused, message))
}
