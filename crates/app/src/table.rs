use hypha_domain::answers::Failure;
use hypha_store::{Ledger, Site};

use crate::Call;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Form {
    Text,
    Number,
    Flag,
    List,
    Choice(&'static [&'static str]),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Parameter {
    pub name: &'static str,
    pub summary: &'static str,
    pub form: Form,
    pub positional: bool,
    pub required: bool,
}

impl Parameter {
    #[must_use]
    pub const fn text(name: &'static str, summary: &'static str) -> Self {
        Self::of(name, summary, Form::Text)
    }

    #[must_use]
    pub const fn number(name: &'static str, summary: &'static str) -> Self {
        Self::of(name, summary, Form::Number)
    }

    #[must_use]
    pub const fn flag(name: &'static str, summary: &'static str) -> Self {
        Self::of(name, summary, Form::Flag)
    }

    #[must_use]
    pub const fn list(name: &'static str, summary: &'static str) -> Self {
        Self::of(name, summary, Form::List)
    }

    #[must_use]
    pub const fn choice(name: &'static str, summary: &'static str, choices: &'static [&'static str]) -> Self {
        Self::of(name, summary, Form::Choice(choices))
    }

    #[must_use]
    pub const fn positional(self) -> Self {
        Self {
            positional: true,
            ..self
        }
    }

    #[must_use]
    pub const fn required(self) -> Self {
        Self { required: true, ..self }
    }

    const fn of(name: &'static str, summary: &'static str, form: Form) -> Self {
        Self {
            name,
            summary,
            form,
            positional: false,
            required: false,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tail {
    Appended,
    Inline,
    Without,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Opening {
    Create,
    Find,
}

#[derive(Debug, Clone, Copy)]
pub struct Context<'a> {
    pub call: &'a Call,
    pub site: &'a Site,
    pub delta: Option<&'a [String]>,
}

#[derive(Debug, Clone, Copy)]
pub struct Verb {
    pub name: &'static str,
    pub summary: &'static str,
    pub agents: bool,
    pub tail: Tail,
    pub opening: Opening,
    pub parameters: &'static [Parameter],
    pub run: fn(&mut Ledger<'_>, &Context<'_>) -> Result<String, Failure>,
    pub salvage: Option<Salvage>,
}

pub type Salvage = fn(&mut Ledger<'_>, &Context<'_>) -> Result<(), Failure>;
