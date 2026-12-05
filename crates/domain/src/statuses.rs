use core::fmt::{self, Display, Formatter};

use crate::answers::{Code, Failure};
use crate::kinds::Kind;
use crate::values::Node;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Status {
    Open,
    Met,
    Dropped,
    Claimed,
    Done,
    Answered,
    Supported,
    Refuted,
    Stated,
    Verified,
    Superseded,
    Retracted,
    Active,
    Acknowledged,
    Expired,
    Current,
    Later,
}

pub const STATUSES: [Status; 17] = [
    Status::Open,
    Status::Met,
    Status::Dropped,
    Status::Claimed,
    Status::Done,
    Status::Answered,
    Status::Supported,
    Status::Refuted,
    Status::Stated,
    Status::Verified,
    Status::Superseded,
    Status::Retracted,
    Status::Active,
    Status::Acknowledged,
    Status::Expired,
    Status::Current,
    Status::Later,
];

impl Status {
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Open => "open",
            Self::Met => "met",
            Self::Dropped => "dropped",
            Self::Claimed => "claimed",
            Self::Done => "done",
            Self::Answered => "answered",
            Self::Supported => "supported",
            Self::Refuted => "refuted",
            Self::Stated => "stated",
            Self::Verified => "verified",
            Self::Superseded => "superseded",
            Self::Retracted => "retracted",
            Self::Active => "active",
            Self::Acknowledged => "acknowledged",
            Self::Expired => "expired",
            Self::Current => "current",
            Self::Later => "later",
        }
    }

    #[must_use]
    pub fn named(name: &str) -> Option<Self> {
        STATUSES.into_iter().find(|status| status.name() == name)
    }

    #[must_use]
    pub const fn settled(self) -> bool {
        matches!(
            self,
            Self::Met | Self::Dropped | Self::Done | Self::Answered | Self::Supported | Self::Refuted
        )
    }

    #[must_use]
    pub const fn current(self) -> bool {
        matches!(self, Self::Stated | Self::Verified | Self::Active | Self::Current)
    }
}

impl Display for Status {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.name())
    }
}

pub fn status_of(kind: Kind, name: &str) -> Result<Status, Failure> {
    Status::named(name)
        .filter(|status| kind.statuses().contains(status))
        .ok_or_else(|| {
            let names = joined(kind.statuses());
            Failure::new(
                Code::Argument,
                format!("a {kind} has no status {name}: use one of {names}"),
            )
        })
}

pub fn status_among(kind: Option<Kind>, name: &str) -> Result<Status, Failure> {
    match kind {
        Some(kind) => status_of(kind, name),
        None => Status::named(name).ok_or_else(|| {
            Failure::new(
                Code::Argument,
                format!("{name} is no status: use one of {}", joined(&STATUSES)),
            )
        }),
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Transition {
    Manual,
    Freeing,
}

pub const TRANSITIONS: [(Kind, Status, Status); 27] = [
    (Kind::Goal, Status::Open, Status::Met),
    (Kind::Goal, Status::Met, Status::Open),
    (Kind::Goal, Status::Open, Status::Dropped),
    (Kind::Goal, Status::Dropped, Status::Open),
    (Kind::Goal, Status::Open, Status::Later),
    (Kind::Goal, Status::Later, Status::Open),
    (Kind::Task, Status::Open, Status::Dropped),
    (Kind::Task, Status::Dropped, Status::Open),
    (Kind::Task, Status::Done, Status::Open),
    (Kind::Task, Status::Open, Status::Later),
    (Kind::Task, Status::Later, Status::Open),
    (Kind::Question, Status::Open, Status::Answered),
    (Kind::Question, Status::Answered, Status::Open),
    (Kind::Question, Status::Open, Status::Dropped),
    (Kind::Question, Status::Dropped, Status::Open),
    (Kind::Hypothesis, Status::Open, Status::Supported),
    (Kind::Hypothesis, Status::Supported, Status::Open),
    (Kind::Hypothesis, Status::Open, Status::Refuted),
    (Kind::Hypothesis, Status::Refuted, Status::Open),
    (Kind::Hypothesis, Status::Open, Status::Dropped),
    (Kind::Hypothesis, Status::Dropped, Status::Open),
    (Kind::Finding, Status::Stated, Status::Verified),
    (Kind::Finding, Status::Stated, Status::Retracted),
    (Kind::Finding, Status::Verified, Status::Retracted),
    (Kind::Hint, Status::Active, Status::Acknowledged),
    (Kind::Hint, Status::Active, Status::Expired),
    (Kind::Hint, Status::Acknowledged, Status::Expired),
];

pub fn transition(node: &Node, to: Status) -> Result<Transition, Failure> {
    let (id, kind, from) = (node.id.as_str(), node.kind, node.status);
    if !kind.statuses().contains(&to) {
        let names = joined(kind.statuses());
        let message = format!("{id} is a {kind}, which has no status {to}: use one of {names}");
        return Err(Failure::new(Code::Argument, message));
    }
    if from == to {
        return Err(refused(format!("{id} is {to} already: nothing to change")));
    }
    if let Some(verb) = elsewhere(node, to) {
        return Err(refused(verb));
    }
    if from == Status::Claimed {
        return Ok(Transition::Freeing);
    }
    if TRANSITIONS.contains(&(kind, from, to)) {
        return Ok(Transition::Manual);
    }
    let allowed: Vec<Status> = TRANSITIONS
        .iter()
        .filter(|(each, start, _)| *each == kind && *start == from)
        .map(|(_, _, end)| *end)
        .collect();
    let fix = if allowed.is_empty() {
        format!("no update leaves {from}; add a new {kind} instead")
    } else {
        format!("from {from}, update allows {}", joined(&allowed))
    };
    Err(refused(format!("{id} cannot go from {from} to {to}: {fix}")))
}

fn elsewhere(node: &Node, to: Status) -> Option<String> {
    let (id, kind) = (node.id.as_str(), node.kind);
    match to {
        Status::Claimed => Some(format!("{id} is claimed only by next: run hypha next --task {id}")),
        Status::Done if node.status == Status::Claimed => {
            Some(format!("{id} is done only by conclude: run hypha conclude --task {id}"))
        }
        Status::Done => Some(format!(
            "{id} is done only by conclude: claim it with hypha next --task {id}, then run hypha conclude"
        )),
        Status::Superseded if !node.status.current() => Some(format!(
            "{id} is {}, and only a current {kind} is superseded: add a new {kind} instead",
            node.status
        )),
        Status::Superseded => Some(format!(
            "{id} is superseded only by a supersedes link: hypha add {kind} \"<title>\" --supersedes {id}"
        )),
        _ => None,
    }
}

fn refused(message: String) -> Failure {
    Failure::new(Code::Refused, message)
}

#[must_use]
pub fn joined(statuses: &[Status]) -> String {
    let names: Vec<&str> = statuses.iter().map(|status| status.name()).collect();
    names.join(", ")
}

#[must_use]
pub fn moved(from: Status, to: Status) -> String {
    format!("{from} -> {to}")
}
