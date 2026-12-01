use core::error::Error;
use core::fmt::{self, Display, Formatter};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Code {
    Exists,
    Missing,
    Storage,
    Protocol,
    Argument,
    Refused,
    Conflict,
    Similar,
}

pub const CODES: [Code; 8] = [
    Code::Exists,
    Code::Missing,
    Code::Storage,
    Code::Protocol,
    Code::Argument,
    Code::Refused,
    Code::Conflict,
    Code::Similar,
];

impl Code {
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Exists => "exists",
            Self::Missing => "missing",
            Self::Storage => "storage",
            Self::Protocol => "protocol",
            Self::Argument => "argument",
            Self::Refused => "refused",
            Self::Conflict => "conflict",
            Self::Similar => "similar",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Failure {
    pub code: Code,
    pub message: String,
}

impl Failure {
    #[must_use]
    pub fn new(code: Code, message: impl Into<String>) -> Self {
        Self {
            code,
            message: message.into(),
        }
    }
}

impl Display for Failure {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        let code = self.code.name();
        match self.message.split_once('\n') {
            Some((first, rest)) => write!(formatter, "{first} [{code}]\n{rest}"),
            None => write!(formatter, "{} [{code}]", self.message),
        }
    }
}

impl Error for Failure {}
