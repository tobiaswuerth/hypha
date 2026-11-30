use core::error::Error;
use core::fmt::{self, Display, Formatter};

pub const UNNAMED: &str = "unnamed: set HYPHA_AGENT to give this agent a name that lasts";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Code {
    Exists,
    Missing,
    Storage,
    Protocol,
}

impl Code {
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Exists => "exists",
            Self::Missing => "missing",
            Self::Storage => "storage",
            Self::Protocol => "protocol",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Failure {
    pub code: Code,
    pub message: String,
}

impl Display for Failure {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        write!(formatter, "{} [{}]", self.message, self.code.name())
    }
}

impl Error for Failure {}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Briefing {
    pub project: String,
    pub agent: Option<String>,
    pub store: String,
    pub sqlite: String,
    pub concerns: Vec<String>,
}

impl Display for Briefing {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        let agent = self
            .agent
            .as_ref()
            .map_or_else(|| UNNAMED.to_owned(), |name| format!("agent {name}"));
        writeln!(formatter, "PROJECT    {}", self.project)?;
        writeln!(formatter, "YOU        {agent}")?;
        writeln!(formatter, "STORE      {} (SQLite {})", self.store, self.sqlite)?;
        if self.concerns.is_empty() {
            return writeln!(formatter, "ATTENTION  none");
        }
        writeln!(formatter, "ATTENTION  {}", self.concerns.len())?;
        self.concerns
            .iter()
            .try_for_each(|concern| writeln!(formatter, "  ! {concern}"))
    }
}
