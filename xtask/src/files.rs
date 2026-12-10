use core::ops::RangeInclusive;
use core::str;
use std::fs;
use std::io::{self, ErrorKind};
use std::iter::once;
use std::path::Path;

use crate::gate::Step;
use crate::scan::numbered;
use crate::shape::Violation;

pub const UNTRACKED: Step = Step {
    program: "git",
    arguments: &["ls-files", "--others", "--exclude-standard", "-z"],
};
pub const IGNORED: Step = Step {
    program: "git",
    arguments: &[
        "ls-files",
        "--others",
        "--ignored",
        "--exclude-standard",
        "--directory",
        "-z",
    ],
};
pub const TRACKED: Step = Step {
    program: "git",
    arguments: &["ls-files", "-z"],
};
pub const MOST_BYTES: usize = 524_288;
pub const LOCK: &str = "Cargo.lock";
pub const BUILT: [&str; 2] = [".rs", ".toml"];
pub const MEMBERS: [&str; 2] = ["crates/", "xtask/"];
pub const BYTE_ORDER_MARK: &str = "\u{feff}";
pub const MARKERS: [&str; 2] = ["<<<<<<< ", ">>>>>>> "];
pub const DIVIDER: &str = "=======";
pub const ESCAPE: u8 = b'%';
pub const MARKS: RangeInclusive<char> = '\u{300}'..='\u{36f}';
pub const UNKNOWN: char = '\u{fffd}';
pub const SHORT: usize = 8;
pub const KEPT: usize = 6;
pub const NAMED: [char; 2] = ['_', '-'];
pub const LEADS: [char; 2] = ['\u{c2}', '\u{c3}'];
pub const WIDE_LEAD: (char, char) = ('\u{e2}', '\u{20ac}');
pub const CONTINUED: RangeInclusive<char> = '\u{80}'..='\u{bf}';
pub const WINDOWS: [char; 27] = [
    '\u{20ac}', '\u{201a}', '\u{192}', '\u{201e}', '\u{2026}', '\u{2020}', '\u{2021}', '\u{2c6}', '\u{2030}',
    '\u{160}', '\u{2039}', '\u{152}', '\u{17d}', '\u{2018}', '\u{2019}', '\u{201c}', '\u{201d}', '\u{2022}',
    '\u{2013}', '\u{2014}', '\u{2dc}', '\u{2122}', '\u{161}', '\u{203a}', '\u{153}', '\u{17e}', '\u{178}',
];

pub fn check(
    root: &Path,
    home: &str,
    capture: &mut dyn FnMut(&Step, &Path) -> Option<Vec<u8>>,
) -> Option<Vec<Violation>> {
    let untracked = paths(&capture(&UNTRACKED, root)?);
    let ignored = paths(&capture(&IGNORED, root)?);
    let tracked = paths(&capture(&TRACKED, root)?);
    let homes = forms(home);
    let mut found: Vec<Violation> = untracked.iter().map(|path| stray(path)).collect();
    found.extend(ignored.iter().filter(|path| built(path)).map(|path| hidden(path)));
    for path in tracked {
        match fs::read(root.join(&path)) {
            Ok(bytes) => found.extend(inspect(&path, &bytes, &homes)),
            Err(error) if error.kind() == ErrorKind::NotFound => {}
            Err(error) => found.push(unread(&path, &error)),
        }
    }
    found.sort_unstable();
    Some(found)
}

#[must_use]
pub fn forms(home: &str) -> Vec<String> {
    let plain = fold(home);
    let plain = plain.trim_end_matches('/');
    let mut characters = plain.chars();
    let drive = match (characters.next(), characters.next(), characters.next()) {
        (Some(letter), Some(':'), Some('/')) | (Some('/'), Some(letter), Some('/')) if letter.is_ascii_alphabetic() => {
            Some((letter, characters.as_str()))
        }
        _ => None,
    };
    match drive {
        Some((letter, rest)) => once(rest.to_owned())
            .chain(short(rest))
            .flat_map(|name| [format!("{letter}:/{name}"), format!("/{letter}/{name}")])
            .collect(),
        None if plain.is_empty() => Vec::new(),
        None => vec![plain.to_owned()],
    }
}

#[must_use]
pub fn fold(text: &str) -> String {
    let decoded = String::from_utf8_lossy(&unescaped(text.as_bytes())).to_lowercase();
    let mut folded = String::with_capacity(decoded.len());
    for character in decoded.chars() {
        match character {
            '/' | '\\' if folded.ends_with('/') => {}
            '\\' => folded.push('/'),
            mark if MARKS.contains(&mark) => {
                folded.pop();
                folded.push(UNKNOWN);
            }
            plain if plain.is_ascii() => folded.push(plain),
            _ => folded.push(UNKNOWN),
        }
    }
    folded
}

fn unescaped(bytes: &[u8]) -> Vec<u8> {
    let mut decoded = Vec::with_capacity(bytes.len());
    let mut rest = bytes;
    while let Some((&byte, tail)) = rest.split_first() {
        let escaped = tail
            .get(..2)
            .filter(|pair| byte == ESCAPE && pair.iter().all(u8::is_ascii_hexdigit))
            .and_then(|pair| u8::from_str_radix(str::from_utf8(pair).ok()?, 16).ok());
        decoded.push(escaped.unwrap_or(byte));
        rest = if escaped.is_some() {
            tail.get(2..).unwrap_or_default()
        } else {
            tail
        };
    }
    decoded
}

fn short(path: &str) -> Option<String> {
    let cut = path.rfind('/').map_or(0, |slash| slash + 1);
    let (parent, name) = path.split_at_checked(cut).unwrap_or_default();
    let kept: String = name.chars().filter(char::is_ascii_alphanumeric).take(KEPT).collect();
    let long = name.chars().count() > SHORT
        || name
            .chars()
            .any(|character| !(character.is_ascii_alphanumeric() || NAMED.contains(&character)));
    (long && !kept.is_empty()).then(|| format!("{parent}{kept}~"))
}

#[must_use]
pub fn paths(listed: &[u8]) -> Vec<String> {
    listed
        .split(|&byte| byte == 0)
        .filter(|path| !path.is_empty())
        .map(|path| String::from_utf8_lossy(path).into_owned())
        .collect()
}

fn built(path: &str) -> bool {
    path == LOCK
        || BUILT.iter().any(|extension| path.ends_with(extension))
        || (path.ends_with('/') && MEMBERS.iter().any(|folder| path.starts_with(folder)))
}

fn unread(path: &str, error: &io::Error) -> Violation {
    violation(
        path,
        1,
        format!(
            "git tracks it, but it cannot be read: {error}: make it a readable file again, or remove it with git rm"
        ),
    )
}

fn stray(path: &str) -> Violation {
    violation(
        path,
        1,
        format!("git neither tracks nor ignores it: git add -N {path}, or name it in .gitignore"),
    )
}

fn hidden(path: &str) -> Violation {
    violation(
        path,
        1,
        "git ignores it, though the build reads it, so a clean checkout builds without it: git add it and drop \
         the rule that ignores it, or delete it"
            .to_owned(),
    )
}

fn inspect(path: &str, bytes: &[u8], homes: &[String]) -> Vec<Violation> {
    let large = (bytes.len() > MOST_BYTES && path != LOCK).then(|| {
        let problem = format!(
            "has {} bytes, more than {MOST_BYTES}: keep generated and large files out of git, or split it",
            bytes.len()
        );
        violation(path, 1, problem)
    });
    let written = if bytes.contains(&0) {
        Vec::new()
    } else {
        text(path, &String::from_utf8_lossy(bytes), homes)
    };
    large.into_iter().chain(written).collect()
}

fn text(path: &str, text: &str, homes: &[String]) -> Vec<Violation> {
    let marked = text.starts_with(BYTE_ORDER_MARK).then(|| {
        violation(
            path,
            1,
            "starts with a byte order mark: save it as UTF-8 without one".to_owned(),
        )
    });
    let open = (!text.is_empty() && !text.ends_with('\n')).then(|| {
        violation(
            path,
            text.lines().count(),
            "does not end with a newline: end its last line with one".to_owned(),
        )
    });
    let lines = numbered(text).flat_map(|(number, line)| {
        let conflicted = (line == DIVIDER || MARKERS.iter().any(|marker| line.starts_with(marker))).then(|| {
            violation(
                path,
                number,
                "holds a merge conflict marker: resolve the conflict and remove the markers".to_owned(),
            )
        });
        let folded = fold(line);
        let leaked = homes.iter().any(|home| folded.contains(home.as_str())).then(|| {
            violation(
                path,
                number,
                "names this machine's home folder: write a path relative to the project".to_owned(),
            )
        });
        let garbled = garbled(line).then(|| {
            violation(
                path,
                number,
                "holds UTF-8 that was read in another encoding and saved again, like \u{c2}\u{b7} for \u{b7}: \
                 restore the characters, and edit with a tool that reads and writes UTF-8"
                    .to_owned(),
            )
        });
        conflicted.into_iter().chain(leaked).chain(garbled)
    });
    marked.into_iter().chain(open).chain(lines).collect()
}

fn garbled(line: &str) -> bool {
    line.chars().zip(line.chars().skip(1)).any(|(lead, next)| {
        let continued = CONTINUED.contains(&next) || WINDOWS.contains(&next);
        (LEADS.contains(&lead) && continued) || (lead, next) == WIDE_LEAD
    })
}

fn violation(path: &str, line: usize, problem: String) -> Violation {
    Violation {
        path: path.to_owned(),
        line,
        problem,
    }
}
