use core::fmt::{self, Display, Formatter};

use crate::answers::{Code, Failure};
use crate::statuses::Status;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Kind {
    Goal,
    Task,
    Question,
    Hypothesis,
    Finding,
    Decision,
    Hint,
    Summary,
}

pub const KINDS: [Kind; 8] = [
    Kind::Goal,
    Kind::Task,
    Kind::Question,
    Kind::Hypothesis,
    Kind::Finding,
    Kind::Decision,
    Kind::Hint,
    Kind::Summary,
];

pub const KIND_NAMES: [&str; 8] = [
    "goal",
    "task",
    "question",
    "hypothesis",
    "finding",
    "decision",
    "hint",
    "summary",
];

impl Kind {
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Goal => "goal",
            Self::Task => "task",
            Self::Question => "question",
            Self::Hypothesis => "hypothesis",
            Self::Finding => "finding",
            Self::Decision => "decision",
            Self::Hint => "hint",
            Self::Summary => "summary",
        }
    }

    #[must_use]
    pub const fn prefix(self) -> &'static str {
        match self {
            Self::Goal => "g",
            Self::Task => "t",
            Self::Question => "q",
            Self::Hypothesis => "hy",
            Self::Finding => "f",
            Self::Decision => "d",
            Self::Hint => "h",
            Self::Summary => "s",
        }
    }

    #[must_use]
    pub const fn plural(self) -> &'static str {
        match self {
            Self::Goal => "goals",
            Self::Task => "tasks",
            Self::Question => "questions",
            Self::Hypothesis => "hypotheses",
            Self::Finding => "findings",
            Self::Decision => "decisions",
            Self::Hint => "hints",
            Self::Summary => "summaries",
        }
    }

    #[must_use]
    pub const fn statuses(self) -> &'static [Status] {
        match self {
            Self::Goal => &[Status::Open, Status::Met, Status::Dropped, Status::Later],
            Self::Task => &[
                Status::Open,
                Status::Claimed,
                Status::Done,
                Status::Dropped,
                Status::Later,
            ],
            Self::Question => &[Status::Open, Status::Answered, Status::Dropped],
            Self::Hypothesis => &[Status::Open, Status::Supported, Status::Refuted, Status::Dropped],
            Self::Finding => &[Status::Stated, Status::Verified, Status::Superseded, Status::Retracted],
            Self::Decision => &[Status::Active, Status::Superseded],
            Self::Hint => &[Status::Active, Status::Acknowledged, Status::Expired],
            Self::Summary => &[Status::Current, Status::Superseded],
        }
    }

    #[must_use]
    pub const fn initial(self) -> Status {
        match self {
            Self::Goal | Self::Task | Self::Question | Self::Hypothesis => Status::Open,
            Self::Finding => Status::Stated,
            Self::Decision | Self::Hint => Status::Active,
            Self::Summary => Status::Current,
        }
    }

    #[must_use]
    pub const fn blocker(self) -> bool {
        matches!(self, Self::Goal | Self::Task | Self::Question | Self::Hypothesis)
    }

    #[must_use]
    pub fn named(name: &str) -> Option<Self> {
        KINDS.into_iter().find(|kind| kind.name() == name)
    }

    #[must_use]
    pub fn of_id(id: &str) -> Option<Self> {
        let (prefix, _) = id.split_once('-')?;
        KINDS.into_iter().find(|kind| kind.prefix() == prefix)
    }
}

impl Display for Kind {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.name())
    }
}

pub fn kind_of(name: &str) -> Result<Kind, Failure> {
    Kind::named(name).ok_or_else(|| {
        Failure::new(
            Code::Argument,
            format!("{name} is no kind: use one of {}", KIND_NAMES.join(", ")),
        )
    })
}
