use crate::answers::{Code, Failure};

pub const PREFIX: &str = "policy.";
pub const SEPARATOR: char = '=';

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Unit {
    Count,
    Seconds,
}

impl Unit {
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Count => "count",
            Self::Seconds => "seconds",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Key {
    Reviews,
    Decisions,
    Obstacles,
    Attempts,
    Silent,
    TidyAt,
    Tidied,
    Tasks,
    SummaryAfter,
    IdleSeconds,
    LongSeconds,
    PlanSeconds,
    ProofSeconds,
}

pub const KEYS: [Key; 13] = [
    Key::Reviews,
    Key::Decisions,
    Key::Obstacles,
    Key::Attempts,
    Key::Silent,
    Key::TidyAt,
    Key::Tidied,
    Key::Tasks,
    Key::SummaryAfter,
    Key::IdleSeconds,
    Key::LongSeconds,
    Key::PlanSeconds,
    Key::ProofSeconds,
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Limit {
    pub key: Key,
    pub name: &'static str,
    pub summary: &'static str,
    pub unit: Unit,
    pub least: usize,
    pub most: usize,
}

impl Limit {
    const fn new(key: Key, name: &'static str, summary: &'static str, unit: Unit, bounds: (usize, usize)) -> Self {
        Self {
            key,
            name,
            summary,
            unit,
            least: bounds.0,
            most: bounds.1,
        }
    }

    #[must_use]
    pub const fn admits(&self, value: usize) -> bool {
        value >= self.least && value <= self.most
    }

    #[must_use]
    pub const fn usual(&self) -> usize {
        USUAL.get(self.key)
    }

    #[must_use]
    pub fn stored(&self) -> String {
        format!("{PREFIX}{}", self.name)
    }
}

impl Key {
    #[must_use]
    pub const fn limit(self) -> Limit {
        match self {
            Self::Reviews => Limit::new(
                self,
                "reviews",
                "review runs a finding gets before it is left to you",
                Unit::Count,
                (0, 10),
            ),
            Self::Decisions => Limit::new(
                self,
                "decisions",
                "decide runs a question to you gets before it reaches you",
                Unit::Count,
                (0, 10),
            ),
            Self::Obstacles => Limit::new(
                self,
                "obstacles",
                "goals that clear the way for a stuck task, one above the other, before you are asked",
                Unit::Count,
                (0, 10),
            ),
            Self::Attempts => Limit::new(
                self,
                "attempts",
                "runs of a task that end without a result before it asks for help",
                Unit::Count,
                (1, 10),
            ),
            Self::Silent => Limit::new(
                self,
                "silent",
                "runs in a row that never call Hypha before the scheduler stops",
                Unit::Count,
                (1, 20),
            ),
            Self::TidyAt => Limit::new(
                self,
                "tidy_at",
                "items to tidy that make a tidy run due",
                Unit::Count,
                (1, 100),
            ),
            Self::Tidied => Limit::new(self, "tidied", "nodes one tidy run may change", Unit::Count, (1, 200)),
            Self::Tasks => Limit::new(
                self,
                "tasks",
                "tasks one plan, rethink or decide run may add",
                Unit::Count,
                (1, 10),
            ),
            Self::SummaryAfter => Limit::new(
                self,
                "summary_after",
                "nodes an area gains after its summary before a summary task is added",
                Unit::Count,
                (1, 1_000),
            ),
            Self::IdleSeconds => Limit::new(
                self,
                "idle_seconds",
                "time an open task or an agent may lie untouched before it is called idle",
                Unit::Seconds,
                (60, 2_592_000),
            ),
            Self::LongSeconds => Limit::new(
                self,
                "long_seconds",
                "time a claim may be held before it is called long",
                Unit::Seconds,
                (60, 604_800),
            ),
            Self::PlanSeconds => Limit::new(
                self,
                "plan_seconds",
                "time a planning round holds the planner's lease",
                Unit::Seconds,
                (30, 86_400),
            ),
            Self::ProofSeconds => Limit::new(
                self,
                "proof_seconds",
                "time between two runs of a goal's check",
                Unit::Seconds,
                (1, 3_600),
            ),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Policy {
    pub reviews: usize,
    pub decisions: usize,
    pub obstacles: usize,
    pub attempts: usize,
    pub silent: usize,
    pub tidy_at: usize,
    pub tidied: usize,
    pub tasks: usize,
    pub summary_after: usize,
    pub idle_seconds: usize,
    pub long_seconds: usize,
    pub plan_seconds: usize,
    pub proof_seconds: usize,
}

pub const USUAL: Policy = Policy {
    reviews: 2,
    decisions: 2,
    obstacles: 2,
    attempts: 2,
    silent: 3,
    tidy_at: 5,
    tidied: 20,
    tasks: 3,
    summary_after: 10,
    idle_seconds: 86_400,
    long_seconds: 7_200,
    plan_seconds: 600,
    proof_seconds: 60,
};

impl Default for Policy {
    fn default() -> Self {
        USUAL
    }
}

impl Policy {
    #[must_use]
    pub const fn get(&self, key: Key) -> usize {
        match key {
            Key::Reviews => self.reviews,
            Key::Decisions => self.decisions,
            Key::Obstacles => self.obstacles,
            Key::Attempts => self.attempts,
            Key::Silent => self.silent,
            Key::TidyAt => self.tidy_at,
            Key::Tidied => self.tidied,
            Key::Tasks => self.tasks,
            Key::SummaryAfter => self.summary_after,
            Key::IdleSeconds => self.idle_seconds,
            Key::LongSeconds => self.long_seconds,
            Key::PlanSeconds => self.plan_seconds,
            Key::ProofSeconds => self.proof_seconds,
        }
    }

    #[must_use]
    pub const fn with(self, key: Key, value: usize) -> Self {
        match key {
            Key::Reviews => Self { reviews: value, ..self },
            Key::Decisions => Self {
                decisions: value,
                ..self
            },
            Key::Obstacles => Self {
                obstacles: value,
                ..self
            },
            Key::Attempts => Self {
                attempts: value,
                ..self
            },
            Key::Silent => Self { silent: value, ..self },
            Key::TidyAt => Self { tidy_at: value, ..self },
            Key::Tidied => Self { tidied: value, ..self },
            Key::Tasks => Self { tasks: value, ..self },
            Key::SummaryAfter => Self {
                summary_after: value,
                ..self
            },
            Key::IdleSeconds => Self {
                idle_seconds: value,
                ..self
            },
            Key::LongSeconds => Self {
                long_seconds: value,
                ..self
            },
            Key::PlanSeconds => Self {
                plan_seconds: value,
                ..self
            },
            Key::ProofSeconds => Self {
                proof_seconds: value,
                ..self
            },
        }
    }
}

#[must_use]
pub fn seconds(count: usize) -> i64 {
    i64::try_from(count).unwrap_or(i64::MAX)
}

#[must_use]
pub fn policy(settings: &[(String, String)]) -> Policy {
    KEYS.iter().fold(USUAL, |made, key| {
        let limit = key.limit();
        let stored = limit.stored();
        let found = settings.iter().find(|(name, _)| *name == stored);
        let value = found
            .and_then(|(_, text)| text.parse::<usize>().ok())
            .filter(|value| limit.admits(*value));
        made.with(*key, value.unwrap_or_else(|| limit.usual()))
    })
}

pub fn named(name: &str) -> Result<Limit, Failure> {
    KEYS.iter()
        .map(|key| key.limit())
        .find(|limit| limit.name == name)
        .ok_or_else(|| {
            let names: Vec<&str> = KEYS.iter().map(|key| key.limit().name).collect();
            let message = format!("no policy key {name:?}: use one of {}", names.join(", "));
            Failure::new(Code::Argument, message)
        })
}

pub fn assignment(text: &str) -> Result<(Key, usize), Failure> {
    let Some((name, value)) = text.split_once(SEPARATOR) else {
        let message = format!("{text:?} sets no key: write key{SEPARATOR}value, like reviews{SEPARATOR}3");
        return Err(Failure::new(Code::Argument, message));
    };
    let limit = named(name.trim())?;
    let value = value.trim();
    let counted = value.parse::<usize>().ok().filter(|number| limit.admits(*number));
    counted.map(|number| (limit.key, number)).ok_or_else(|| {
        let message = format!(
            "{}{SEPARATOR}{value} is not allowed: write a whole number from {} to {} ({})",
            limit.name,
            limit.least,
            limit.most,
            limit.unit.name()
        );
        Failure::new(Code::Argument, message)
    })
}

#[must_use]
pub fn numbered(text: &str, policy: &Policy) -> String {
    KEYS.iter().fold(text.to_owned(), |text, key| {
        text.replace(&format!("{{{}}}", key.limit().name), &policy.get(*key).to_string())
    })
}
