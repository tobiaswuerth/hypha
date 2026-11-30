use std::collections::BTreeMap;

use crate::scan::{Scanned, scan};
use crate::shape::Violation;
use crate::workspace::{SHIPPED, Source, Workspace};

pub const MOST_LINES: usize = 400;
pub const UNSHIPPED: [&str; 2] = ["crates/testkit/", "xtask/"];
pub const DECLARING: [&str; 5] = ["struct", "enum", "trait", "type", "union"];
pub const STANDARD: &str = "std::";
pub const CALL: char = '.';

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Effect {
    pub does: &'static str,
    pub uses: &'static [&'static str],
    pub homes: &'static [&'static str],
}

pub const EFFECTS: [Effect; 7] = [
    Effect {
        does: "reads the environment",
        uses: &["std::env"],
        homes: &["crates/hypha/"],
    },
    Effect {
        does: "starts or ends a process",
        uses: &["std::process"],
        homes: &["crates/hypha/"],
    },
    Effect {
        does: "reads a clock",
        uses: &["std::time"],
        homes: &["crates/hypha/"],
    },
    Effect {
        does: "reads or writes a stream",
        uses: &["std::io"],
        homes: &["crates/hypha/"],
    },
    Effect {
        does: "touches the disk",
        uses: &[
            "std::fs",
            ".canonicalize()",
            ".exists()",
            ".is_dir()",
            ".is_file()",
            ".metadata()",
            ".read_dir()",
            ".try_exists()",
        ],
        homes: &["crates/store/"],
    },
    Effect {
        does: "opens the network",
        uses: &["std::net"],
        homes: &[],
    },
    Effect {
        does: "starts a thread",
        uses: &["std::thread"],
        homes: &[],
    },
];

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
    found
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
    let lines = source.text.lines().count();
    let long = (lines > MOST_LINES).then(|| {
        violation(
            source,
            1,
            format!("has {lines} lines, more than {MOST_LINES}: split it by what it is for"),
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
    comments.chain(long).chain(silenced).collect()
}

fn held(source: &Source, scanned: &Scanned) -> Vec<Violation> {
    let tested = numbered(&scanned.code).filter(|(_, line)| line.contains("#[cfg(test)]") || line.contains("#[test]"));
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

fn reaches(source: &Source, code: &str) -> Vec<Violation> {
    let named = modules(code)
        .into_iter()
        .map(|(number, module)| (number, format!("{STANDARD}{module}")));
    let called = numbered(code).flat_map(|(number, line)| {
        let calls = EFFECTS
            .iter()
            .flat_map(|effect| effect.uses)
            .filter(|used| used.starts_with(CALL));
        calls
            .filter(move |call| line.contains(**call))
            .map(move |call| (number, (*call).to_owned()))
    });
    let foreign = named.chain(called).filter_map(|(number, used)| {
        let effect = EFFECTS.iter().find(|effect| effect.uses.contains(&used.as_str()))?;
        let away = !effect.homes.iter().any(|home| source.path.starts_with(home));
        away.then(|| violation(source, number, misplaced(&used, effect)))
    });
    foreign.collect()
}

fn misplaced(used: &str, effect: &Effect) -> String {
    let homes = if effect.homes.is_empty() {
        "no crate".to_owned()
    } else {
        format!("only {}", effect.homes.join(", "))
    };
    format!(
        "{used} {}, which {homes} may do: take the value as a parameter",
        effect.does
    )
}

#[must_use]
pub fn modules(code: &str) -> Vec<(usize, String)> {
    let mut found = Vec::new();
    for (start, _) in code.match_indices(STANDARD) {
        let number = code[..start].matches('\n').count() + 1;
        let rest = &code[start + STANDARD.len()..];
        let named = match rest.strip_prefix('{') {
            Some(group) => outer(group).split(',').map(leading).collect(),
            None => vec![leading(rest)],
        };
        let named = named.into_iter().filter(|module| !module.is_empty());
        found.extend(named.map(|module| (number, module)));
    }
    found
}

fn outer(group: &str) -> String {
    let mut depth = 0_usize;
    let mut outer = String::new();
    for character in group.chars() {
        match (character, depth) {
            ('}', 0) => break,
            ('}', _) => depth -= 1,
            ('{', _) => depth += 1,
            (_, 0) => outer.push(character),
            _ => {}
        }
    }
    outer
}

fn leading(text: &str) -> String {
    text.trim_start()
        .chars()
        .take_while(|&character| character.is_alphanumeric() || character == '_')
        .collect()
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

fn silences(line: &str) -> bool {
    (line.contains("#[") || line.contains("#![")) && (line.contains("allow(") || line.contains("expect("))
}

fn keeps(line: &str) -> bool {
    let first = line.split_whitespace().find(|word| !word.starts_with("pub"));
    first == Some("static") || line.contains("thread_local!")
}

fn numbered(code: &str) -> impl Iterator<Item = (usize, &str)> {
    code.lines().enumerate().map(|(index, line)| (index + 1, line))
}

fn violation(source: &Source, line: usize, problem: String) -> Violation {
    Violation {
        path: source.path.clone(),
        line,
        problem,
    }
}
