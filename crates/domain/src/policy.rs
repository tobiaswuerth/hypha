use crate::answers::{Code, Failure};
use crate::limits::FIXED;

pub const PREFIX: &str = "policy.";
pub const SEPARATOR: char = '=';
pub const RETIRED: [&str; 8] = [
    "obstacles",
    "decisions",
    "tidied",
    "summary_after",
    "idle_seconds",
    "long_seconds",
    "plan_seconds",
    "proof_seconds",
];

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
    Attempts,
    Silent,
    TidyAt,
    Tasks,
    Overview,
}

pub const KEYS: [Key; 6] = [
    Key::Reviews,
    Key::Attempts,
    Key::Silent,
    Key::TidyAt,
    Key::Tasks,
    Key::Overview,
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
                "review runs a finding gets before it stays unverified",
                Unit::Count,
                (0, 10),
            ),
            Self::Attempts => Limit::new(
                self,
                "attempts",
                "runs of a task that end without a result before it is stuck",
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
            Self::Tasks => Limit::new(
                self,
                "tasks",
                "tasks one plan run may add, or as many as agents work at once",
                Unit::Count,
                (1, 10),
            ),
            Self::Overview => Limit::new(
                self,
                "overview",
                "runs after which a tidy run writes the summary of the whole project anew; 0: never",
                Unit::Count,
                (0, 1000),
            ),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Policy {
    pub reviews: usize,
    pub attempts: usize,
    pub silent: usize,
    pub tidy_at: usize,
    pub tasks: usize,
    pub overview: usize,
}

pub const USUAL: Policy = Policy {
    reviews: 2,
    attempts: 2,
    silent: 3,
    tidy_at: 5,
    tasks: 3,
    overview: 0,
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
            Key::Attempts => self.attempts,
            Key::Silent => self.silent,
            Key::TidyAt => self.tidy_at,
            Key::Tasks => self.tasks,
            Key::Overview => self.overview,
        }
    }

    #[must_use]
    pub const fn with(self, key: Key, value: usize) -> Self {
        match key {
            Key::Reviews => Self { reviews: value, ..self },
            Key::Attempts => Self {
                attempts: value,
                ..self
            },
            Key::Silent => Self { silent: value, ..self },
            Key::TidyAt => Self { tidy_at: value, ..self },
            Key::Tasks => Self { tasks: value, ..self },
            Key::Overview => Self {
                overview: value,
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

#[must_use]
pub fn retired(name: &str) -> bool {
    RETIRED.contains(&name)
}

#[must_use]
pub fn stale(settings: &[(String, String)]) -> Vec<String> {
    settings
        .iter()
        .map(|(name, _)| name)
        .filter(|name| {
            name.strip_prefix(PREFIX)
                .is_some_and(|key| !KEYS.iter().any(|known| known.limit().name == key))
        })
        .cloned()
        .collect()
}

pub fn named(name: &str) -> Result<Limit, Failure> {
    KEYS.iter()
        .map(|key| key.limit())
        .find(|limit| limit.name == name)
        .ok_or_else(|| {
            let names: Vec<&str> = KEYS.iter().map(|key| key.limit().name).collect();
            let message = if retired(name) {
                format!("{name} is no policy key any more: use one of {}", names.join(", "))
            } else {
                format!("no policy key {name:?}: use one of {}", names.join(", "))
            };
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
    let keyed = KEYS.iter().fold(text.to_owned(), |text, key| {
        text.replace(&format!("{{{}}}", key.limit().name), &policy.get(*key).to_string())
    });
    FIXED.iter().fold(keyed, |text, fixed| {
        text.replace(&format!("{{{}}}", fixed.name), &fixed.value.to_string())
    })
}
