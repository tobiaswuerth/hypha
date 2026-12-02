use std::collections::BTreeSet;

use crate::effects::named;
use crate::scan::{numbered, scan, words};
use crate::shape::Violation;
use crate::workspace::{Member, SHIPPED, Source, TESTS, Workspace};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Lesson {
    pub scopes: &'static [&'static str],
    pub patterns: &'static [&'static str],
    pub cause: &'static str,
    pub fix: &'static str,
}

pub const LESSONS: [Lesson; 2] = [
    Lesson {
        scopes: &[TESTS],
        patterns: &["std::time", "tokio::time", "Instant", "SystemTime", "sleep"],
        cause: "a clock in a test, which passes or fails by the machine and its load",
        fix: "pass the time in as a value, or wait for the outcome (join the thread, wait on the child)",
    },
    Lesson {
        scopes: &[SHIPPED, TESTS],
        patterns: &["HashMap", "HashSet"],
        cause: "a hashed collection, which iterates in an order that changes from run to run",
        fix: "use a BTreeMap or a BTreeSet",
    },
];

#[must_use]
pub fn check(workspace: &Workspace) -> Vec<Violation> {
    let mut found = Vec::new();
    for member in &workspace.members {
        for lesson in &LESSONS {
            for source in scoped(member, lesson) {
                let code = scan(&source.text).code;
                let modules = named(&code)
                    .into_iter()
                    .filter(|(_, module)| lesson.patterns.contains(&module.as_str()))
                    .map(|(number, _)| number);
                let worded = numbered(&code)
                    .filter(|(_, line)| words(line).any(|word| lesson.patterns.contains(&word)))
                    .map(|(number, _)| number);
                let lines: BTreeSet<usize> = modules.chain(worded).collect();
                found.extend(lines.into_iter().map(|number| Violation {
                    path: source.path.clone(),
                    line: number,
                    problem: format!("{}: {}", lesson.cause, lesson.fix),
                }));
            }
        }
    }
    found
}

fn scoped<'member>(member: &'member Member, lesson: &Lesson) -> impl Iterator<Item = &'member Source> {
    let scopes: Vec<String> = lesson
        .scopes
        .iter()
        .map(|scope| format!("{}/{scope}/", member.folder))
        .collect();
    member
        .sources
        .iter()
        .filter(move |source| scopes.iter().any(|scope| source.path.starts_with(scope)))
}
