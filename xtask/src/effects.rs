use crate::scan::{numbered, paths, words};
use crate::shape::Violation;
use crate::workspace::Source;

pub const LIBRARIES: [&str; 2] = ["std::", "tokio::"];
pub const CALL: char = '.';
pub const PATH: &str = "::";
pub const ARGUMENTS: &str = "()";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Effect {
    pub does: &'static str,
    pub uses: &'static [&'static str],
    pub homes: &'static [&'static str],
}

pub const EFFECTS: [Effect; 14] = [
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
        uses: &["std::time", "Instant"],
        homes: &["crates/hypha/"],
    },
    Effect {
        does: "waits on a timer",
        uses: &["tokio::time"],
        homes: &["crates/hypha/", "crates/mcp/", "crates/web/"],
    },
    Effect {
        does: "draws a random value",
        uses: &["RandomState"],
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
            ".is_symlink()",
            ".metadata()",
            ".read_dir()",
            ".read_link()",
            ".symlink_metadata()",
            ".try_exists()",
        ],
        homes: &["crates/store/"],
    },
    Effect {
        does: "reaches into one operating system",
        uses: &["std::os"],
        homes: &["crates/store/"],
    },
    Effect {
        does: "opens the network",
        uses: &["std::net", "tokio::net"],
        homes: &["crates/web/"],
    },
    Effect {
        does: "starts a thread",
        uses: &["std::thread"],
        homes: &[],
    },
    Effect {
        does: "touches the disk",
        uses: &["tokio::fs"],
        homes: &[],
    },
    Effect {
        does: "starts or ends a process",
        uses: &["tokio::process"],
        homes: &[],
    },
    Effect {
        does: "waits for a signal",
        uses: &["tokio::signal"],
        homes: &[],
    },
    Effect {
        does: "handles a signal",
        uses: &["ctrlc"],
        homes: &["crates/hypha/"],
    },
];

#[must_use]
pub fn reaches(source: &Source, code: &str) -> Vec<Violation> {
    let called = numbered(code).flat_map(|(number, line)| {
        let unnamed = EFFECTS
            .iter()
            .flat_map(|effect| effect.uses)
            .filter(|used| !used.contains(PATH));
        unnamed
            .filter(move |used| mentions(line, used))
            .map(move |used| (number, (*used).to_owned()))
    });
    let foreign = named(code).into_iter().chain(called).filter_map(|(number, used)| {
        let effect = EFFECTS.iter().find(|effect| effect.uses.contains(&used.as_str()))?;
        let away = !effect.homes.iter().any(|home| source.path.starts_with(home));
        away.then(|| Violation {
            path: source.path.clone(),
            line: number,
            problem: misplaced(&used, effect),
        })
    });
    foreign.collect()
}

#[must_use]
pub fn named(code: &str) -> Vec<(usize, String)> {
    let mut found = Vec::new();
    for library in LIBRARIES {
        for (start, _) in code.match_indices(library) {
            let (before, from) = code.split_at_checked(start).unwrap_or_default();
            let number = before.matches('\n').count() + 1;
            let rest = from.strip_prefix(library).unwrap_or_default();
            let modules = match rest.strip_prefix('{') {
                Some(group) => outer(group).split(',').map(leading).collect(),
                None => vec![leading(rest)],
            };
            let modules = modules.into_iter().filter(|module| !module.is_empty());
            found.extend(modules.map(|module| (number, format!("{library}{module}"))));
        }
    }
    found
}

#[must_use]
pub fn leading(text: &str) -> String {
    text.trim_start()
        .chars()
        .take_while(|&character| character.is_alphanumeric() || character == '_')
        .collect()
}

#[must_use]
pub fn mentions(line: &str, used: &str) -> bool {
    match used.strip_prefix(CALL) {
        Some(call) => {
            let path = format!("{PATH}{}", call.trim_end_matches(ARGUMENTS));
            line.contains(used) || paths(line).any(|named| named.ends_with(&path))
        }
        None => words(line).any(|word| word == used),
    }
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
