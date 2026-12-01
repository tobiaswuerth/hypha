use std::collections::BTreeMap;

use crate::scan::{numbered, scan};
use crate::shape::Violation;
use crate::workspace::{Member, SHIPPED, TESTS, Workspace};

pub const ROOTS: [&str; 2] = ["lib.rs", "main.rs"];
pub const NESTED: &str = "mod.rs";
pub const TESTED_ROOTS: [&str; 2] = [NESTED, "main.rs"];
pub const EXTENSION: &str = ".rs";
pub const ELSEWHERE: [(&str, &str); 2] = [
    (
        "#[path",
        "points a module at its file with #[path]: name the file after its module, and drop the attribute",
    ),
    (
        "include!(",
        "pastes a file into the code with include!, out of every check's sight: make the file a module",
    ),
];

#[must_use]
pub fn check(workspace: &Workspace) -> Vec<Violation> {
    workspace.members.iter().flat_map(orphans).collect()
}

fn orphans(member: &Member) -> Vec<Violation> {
    let code: BTreeMap<&str, String> = member
        .sources
        .iter()
        .map(|source| (source.path.as_str(), scan(&source.text).code))
        .collect();
    let shipped = format!("{}/{SHIPPED}/", member.folder);
    let tested = format!("{}/{TESTS}/", member.folder);
    let tests: Vec<String> = code
        .keys()
        .filter(|path| path.strip_prefix(&tested).is_some_and(|file| !file.contains('/')))
        .map(|path| (*path).to_owned())
        .collect();
    let elsewhere = code.iter().flat_map(|(path, text)| {
        numbered(text).flat_map(move |(number, line)| {
            ELSEWHERE
                .iter()
                .filter(move |(marker, _)| line.contains(marker))
                .map(move |(_, problem)| violation(path, number, (*problem).to_owned()))
        })
    });
    let undeclared = code.keys().filter_map(|path| {
        let (stem, parents) = match path.strip_prefix(&shipped) {
            Some(relative) => parent_files(&shipped, relative, &ROOTS)?,
            None => tested_parent_files(&tested, &tests, path.strip_prefix(&tested)?)?,
        };
        let declared = parents
            .iter()
            .filter_map(|parent| code.get(parent.as_str()))
            .any(|text| declares(text, stem));
        let hint = parents
            .iter()
            .find(|parent| code.contains_key(parent.as_str()))
            .or(parents.first())
            .unwrap_or(&tested);
        let problem = format!(
            "no module declares it, so nothing compiles, lints or covers it: add mod {stem}; to {hint}, \
             or delete the file"
        );
        (!declared).then(|| violation(path, 1, problem))
    });
    elsewhere.chain(undeclared).collect()
}

fn parent_files<'path>(base: &str, relative: &'path str, roots: &[&str]) -> Option<(&'path str, Vec<String>)> {
    if roots.contains(&relative) {
        return None;
    }
    let (folder, file) = relative.rsplit_once('/').unwrap_or(("", relative));
    let (folder, stem) = if file == NESTED {
        folder.rsplit_once('/').unwrap_or(("", folder))
    } else {
        (folder, file.strip_suffix(EXTENSION).unwrap_or(file))
    };
    let parents = if folder.is_empty() {
        roots.iter().map(|root| format!("{base}{root}")).collect()
    } else {
        vec![format!("{base}{folder}{EXTENSION}"), format!("{base}{folder}/{NESTED}")]
    };
    Some((stem, parents))
}

fn tested_parent_files<'path>(
    tested: &str,
    tests: &[String],
    relative: &'path str,
) -> Option<(&'path str, Vec<String>)> {
    let (folder, file) = relative.split_once('/')?;
    if file == NESTED {
        Some((folder, tests.to_vec()))
    } else {
        parent_files(&format!("{tested}{folder}/"), file, &TESTED_ROOTS)
    }
}

fn declares(code: &str, stem: &str) -> bool {
    code.lines().any(|line| {
        let mut words = line.split_whitespace().skip_while(|word| word.starts_with("pub"));
        words.next() == Some("mod") && words.next().and_then(|word| word.strip_suffix(';')) == Some(stem)
    })
}

fn violation(path: &str, line: usize, problem: String) -> Violation {
    Violation {
        path: path.to_owned(),
        line,
        problem,
    }
}
