use core::fmt::{self, Display, Formatter};

use crate::workspace::Workspace;
use crate::{lessons, manifests, modules, sources};

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Violation {
    pub path: String,
    pub line: usize,
    pub problem: String,
}

impl Display for Violation {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}:{}: {}", self.path, self.line, self.problem)
    }
}

#[must_use]
pub fn violations(workspace: &Workspace) -> Vec<Violation> {
    let mut found = manifests::check(workspace);
    found.extend(sources::check(workspace));
    found.extend(modules::check(workspace));
    found.extend(lessons::check(workspace));
    found.sort_unstable();
    found
}
