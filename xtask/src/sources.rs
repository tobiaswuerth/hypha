use std::collections::BTreeMap;

use crate::effects::{leading, reaches};
use crate::scan::{Scanned, numbered, scan, words};
use crate::shape::Violation;
use crate::workspace::{SHIPPED, Source, Workspace};

pub const MOST_LINES: usize = 400;
pub const SPLIT: &str = "split it by what it is for";
pub const SPLIT_PAGE: &str = "split it by what it is for, and name each new file where the page lists its files: \
                              PAGES in crates/web/src/routes.rs, index.html or tests/order.test.js";
pub const UNSHIPPED: [&str; 2] = ["crates/testkit/", "xtask/"];
pub const DECLARING: [&str; 5] = ["struct", "enum", "trait", "type", "union"];
pub const TEST: &str = "test";
pub const LEVELS: [&str; 3] = ["allow(", "expect(", "warn("];

#[must_use]
pub fn check(workspace: &Workspace) -> Vec<Violation> {
    let scanned: Vec<(&Source, Scanned)> = workspace
        .members
        .iter()
        .flat_map(|member| &member.sources)
        .map(|source| (source, scan(&source.text)))
        .collect();
    let shipped: Vec<(&Source, &Scanned)> = scanned
        .iter()
        .filter(|(source, _)| ships(source))
        .map(|(source, scanned)| (*source, scanned))
        .collect();
    let mut found: Vec<Violation> = scanned
        .iter()
        .flat_map(|(source, scanned)| written(source, scanned))
        .collect();
    found.extend(shipped.iter().flat_map(|(source, scanned)| held(source, scanned)));
    found.extend(renamed(&shipped));
    found.extend(workspace.pages.iter().filter_map(|page| long(page, SPLIT_PAGE)));
    found
}

fn long(source: &Source, fix: &str) -> Option<Violation> {
    let lines = source.text.lines().count();
    (lines > MOST_LINES).then(|| violation(source, 1, format!("has {lines} lines, more than {MOST_LINES}: {fix}")))
}

fn ships(source: &Source) -> bool {
    source.path.contains(&format!("/{SHIPPED}/"))
}

fn written(source: &Source, scanned: &Scanned) -> Vec<Violation> {
    let comments = scanned.comments.iter().map(|&line| {
        violation(
            source,
            line,
            "holds a comment: say it with a name, a type or a test".to_owned(),
        )
    });
    let silenced = numbered(&scanned.code)
        .filter(|(_, line)| silences(line))
        .map(|(number, _)| {
            violation(
                source,
                number,
                "silences a check: change the code, or ask the maintainer".to_owned(),
            )
        });
    comments.chain(long(source, SPLIT)).chain(silenced).collect()
}

fn held(source: &Source, scanned: &Scanned) -> Vec<Violation> {
    let tested = numbered(&scanned.code).filter(|(_, line)| marks_a_test(line));
    let tested = tested.map(|(number, _)| {
        violation(
            source,
            number,
            "tests beside the code: test through public functions, in the crate's tests/".to_owned(),
        )
    });
    let kept = numbered(&scanned.code)
        .filter(|(_, line)| keeps(line))
        .map(|(number, _)| {
            violation(
                source,
                number,
                "keeps state for the whole process: pass the value in, or make it a `const`".to_owned(),
            )
        });
    let free = UNSHIPPED.iter().any(|folder| source.path.starts_with(folder));
    let reaching = if free {
        Vec::new()
    } else {
        reaches(source, &scanned.code)
    };
    tested.chain(kept).chain(reaching).collect()
}

fn renamed(shipped: &[(&Source, &Scanned)]) -> Vec<Violation> {
    let mut first: BTreeMap<String, String> = BTreeMap::new();
    let mut found = Vec::new();
    for (source, scanned) in shipped {
        for (number, name) in numbered(&scanned.code).filter_map(|(number, line)| Some((number, declared(line)?))) {
            if let Some(place) = first.get(&name) {
                let problem = format!("{name} is declared in {place} too: give each type a name of its own");
                found.push(violation(source, number, problem));
            } else {
                first.insert(name, format!("{}:{number}", source.path));
            }
        }
    }
    found
}

fn declared(line: &str) -> Option<String> {
    let mut words = line.split_whitespace().skip_while(|word| word.starts_with("pub"));
    let declares = !line.starts_with(char::is_whitespace) && DECLARING.contains(&words.next()?);
    declares.then(|| leading(words.next().unwrap_or_default()))
}

fn attribute(line: &str) -> bool {
    line.contains("#[") || line.contains("#![")
}

fn silences(line: &str) -> bool {
    attribute(line) && LEVELS.iter().any(|level| line.contains(level))
}

fn marks_a_test(line: &str) -> bool {
    attribute(line) && words(line).any(|word| word == TEST)
}

fn keeps(line: &str) -> bool {
    let first = line.split_whitespace().find(|word| !word.starts_with("pub"));
    first == Some("static") || line.contains("thread_local!")
}

fn violation(source: &Source, line: usize, problem: String) -> Violation {
    Violation {
        path: source.path.clone(),
        line,
        problem,
    }
}
