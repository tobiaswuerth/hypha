use core::fmt::{self, Display, Formatter};

use crate::ago::{elapsed, span};
use crate::fields::DEFAULT_PRIORITY;
use crate::kinds::Kind;
use crate::relations::Relation;
use crate::statuses::Status;
use crate::work::NO_RESULT;

pub const EVERYONE: &str = "all";
pub const HUMAN: &str = "human";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Claim {
    pub owner: String,
    pub session: u64,
    pub lease_until: i64,
    pub taken_at: i64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Node {
    pub id: String,
    pub kind: Kind,
    pub title: String,
    pub body: String,
    pub status: Status,
    pub area: String,
    pub tags: Vec<String>,
    pub refs: Vec<String>,
    pub criterion: String,
    pub recipient: String,
    pub priority: i64,
    pub author: String,
    pub created_at: i64,
    pub created_seq: i64,
    pub updated_at: i64,
    pub version: i64,
    pub review: bool,
    pub fence: i64,
    pub claim: Option<Claim>,
}

impl Node {
    #[must_use]
    pub fn new(id: &str, kind: Kind, title: &str) -> Self {
        Self {
            id: id.to_owned(),
            kind,
            title: title.to_owned(),
            body: String::new(),
            status: kind.initial(),
            area: String::new(),
            tags: Vec::new(),
            refs: Vec::new(),
            criterion: String::new(),
            recipient: String::new(),
            priority: DEFAULT_PRIORITY,
            author: String::new(),
            created_at: 0,
            created_seq: 0,
            updated_at: 0,
            version: 1,
            review: false,
            fence: 0,
            claim: None,
        }
    }

    #[must_use]
    pub fn lacks_evidence(&self, derived_from: &[Kind]) -> bool {
        let current = self.kind == Kind::Finding && self.status.current() && !self.no_result();
        current && self.refs.is_empty() && !derived_from.contains(&Kind::Finding)
    }

    #[must_use]
    pub fn no_result(&self) -> bool {
        self.kind == Kind::Finding && self.title.starts_with(NO_RESULT)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Link {
    pub source: String,
    pub target: String,
    pub relation: Relation,
    pub label: String,
    pub author: String,
    pub seq: i64,
}

impl Link {
    #[must_use]
    pub fn new(source: &str, relation: Relation, target: &str) -> Self {
        Self {
            source: source.to_owned(),
            target: target.to_owned(),
            relation,
            label: String::new(),
            author: String::new(),
            seq: 0,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Operation {
    Add,
    Edit,
    Status,
    Link,
    Unlink,
    Claim,
    Release,
    Conclude,
    Checkpoint,
    Review,
    Verify,
    Supersede,
    Retract,
    Hint,
}

pub const OPERATIONS: [Operation; 14] = [
    Operation::Add,
    Operation::Edit,
    Operation::Status,
    Operation::Link,
    Operation::Unlink,
    Operation::Claim,
    Operation::Release,
    Operation::Conclude,
    Operation::Checkpoint,
    Operation::Review,
    Operation::Verify,
    Operation::Supersede,
    Operation::Retract,
    Operation::Hint,
];

impl Operation {
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Add => "add",
            Self::Edit => "edit",
            Self::Status => "status",
            Self::Link => "link",
            Self::Unlink => "unlink",
            Self::Claim => "claim",
            Self::Release => "release",
            Self::Conclude => "conclude",
            Self::Checkpoint => "checkpoint",
            Self::Review => "review",
            Self::Verify => "verify",
            Self::Supersede => "supersede",
            Self::Retract => "retract",
            Self::Hint => "hint",
        }
    }

    #[must_use]
    pub fn named(name: &str) -> Option<Self> {
        OPERATIONS.into_iter().find(|operation| operation.name() == name)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Change {
    pub seq: i64,
    pub at: i64,
    pub actor: String,
    pub entity: String,
    pub operation: Operation,
    pub detail: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Checkpoint {
    pub task: String,
    pub seq: i64,
    pub at: i64,
    pub agent: String,
    pub done: String,
    pub remaining: String,
    pub decisions: String,
    pub uncertain: String,
    pub late: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Agent {
    pub name: String,
    pub seen: i64,
    pub last_at: i64,
    pub session: u64,
}

impl Agent {
    #[must_use]
    pub fn crowded(&self, session: u64, now: i64, window: i64) -> bool {
        let recent = now.saturating_sub(self.last_at) < window;
        self.session != 0 && session != 0 && self.session != session && recent
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Run {
    pub name: String,
    pub command: String,
    pub started_at: i64,
    pub until: i64,
    pub stop: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Lease {
    pub name: String,
    pub owner: String,
    pub until: i64,
    pub seq: i64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Marker {
    Review,
    Claimed { owner: String, left: i64 },
    LeaseExpired,
    NoEvidence,
    Checkpointed { elapsed: i64 },
}

impl Display for Marker {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        match self {
            Self::Review => formatter.write_str("[review]"),
            Self::Claimed { owner, left } => write!(formatter, "[claimed by {owner}, {} left]", span(*left)),
            Self::LeaseExpired => formatter.write_str("[lease expired]"),
            Self::NoEvidence => formatter.write_str("[no evidence]"),
            Self::Checkpointed { elapsed: seconds } => write!(formatter, "[checkpoint {}]", elapsed(*seconds)),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Job {
    pub n: i64,
    pub name: String,
    pub profile: String,
    pub node: String,
    pub started_at: i64,
    pub ended_at: i64,
    pub ending: String,
    pub result: String,
    pub started_seq: i64,
    pub ended_seq: i64,
    pub ended_n: i64,
}

impl Job {
    #[must_use]
    pub fn new(name: &str, profile: &str, node: &str, started_at: i64) -> Self {
        Self {
            n: 0,
            name: name.to_owned(),
            profile: profile.to_owned(),
            node: node.to_owned(),
            started_at,
            ended_at: 0,
            ending: String::new(),
            result: String::new(),
            started_seq: 0,
            ended_seq: 0,
            ended_n: 0,
        }
    }
}
