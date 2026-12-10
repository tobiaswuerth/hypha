use std::collections::BTreeSet;
use std::fs;
use std::path::{Component, Path, PathBuf};

use serde_json::Value;

use crate::files::{TRACKED, paths};
use crate::gate::Step;
use crate::shape::Violation;

pub const BUILD: Step = Step {
    program: "cargo",
    arguments: &[
        "clippy",
        "--workspace",
        "--all-targets",
        "--locked",
        "--message-format=json",
    ],
};
pub const READ_UNTRACKED: &str = "the build reads it, but git does not track it, so a clean checkout builds without it: \
                                  git add it, and drop the rule that ignores it if one does";
pub const CASED: &str = "the build reads it by this name, but git tracks it as";
pub const WRITE_AS_TRACKED: &str =
    ", and a system that tells case apart builds without it: write the name as git tracks it";
pub const LEFT_NO_LIST: &str = "the build left no list of the files it read here: run cargo clean, then the gate again";
pub const MEMBER: &str = "path+file://";
pub const ARTIFACT: &str = "compiler-artifact";
pub const RULE_END: char = ':';
pub const ESCAPED_SPACE: &str = "\\ ";
pub const NOTE: char = '#';
const LIBRARY: &str = "lib";
const LIST: &str = "d";

pub fn check(root: &Path, capture: &mut dyn FnMut(&Step, &Path) -> Option<Vec<u8>>) -> Option<Vec<Violation>> {
    let built = capture(&BUILD, root)?;
    let tracked: BTreeSet<String> = paths(&capture(&TRACKED, root)?).into_iter().collect();
    let mut found = BTreeSet::new();
    for list in lists(&built) {
        let Ok(text) = fs::read_to_string(&list) else {
            found.insert(violation(list.display().to_string(), LEFT_NO_LIST));
            continue;
        };
        let untracked = read(&text)
            .filter_map(|written| inside(root, &written))
            .filter(|path| !tracked.contains(path))
            .map(|path| unknown(path, &tracked));
        found.extend(untracked);
    }
    Some(found.into_iter().collect())
}

fn unknown(path: String, tracked: &BTreeSet<String>) -> Violation {
    let lower = path.to_lowercase();
    match tracked.iter().find(|name| name.to_lowercase() == lower) {
        Some(name) => violation(path, &format!("{CASED} {name}{WRITE_AS_TRACKED}")),
        None => violation(path, READ_UNTRACKED),
    }
}

fn violation(path: String, problem: &str) -> Violation {
    Violation {
        path,
        line: 1,
        problem: problem.to_owned(),
    }
}

fn lists(built: &[u8]) -> BTreeSet<PathBuf> {
    String::from_utf8_lossy(built)
        .lines()
        .filter_map(|line| serde_json::from_str::<Value>(line).ok())
        .filter(|message| message.get("reason").and_then(Value::as_str) == Some(ARTIFACT))
        .filter(|message| {
            message
                .get("package_id")
                .and_then(Value::as_str)
                .is_some_and(|package| package.starts_with(MEMBER))
        })
        .flat_map(|message| {
            message
                .get("filenames")
                .and_then(Value::as_array)
                .cloned()
                .unwrap_or_default()
        })
        .filter_map(|output| output.as_str().map(listed))
        .collect()
}

fn listed(output: &str) -> PathBuf {
    let output = Path::new(output);
    let stem = output.file_stem().unwrap_or_default().to_string_lossy();
    let unit = stem.strip_prefix(LIBRARY).unwrap_or(&stem);
    output.with_file_name(format!("{unit}.{LIST}"))
}

fn read(text: &str) -> impl Iterator<Item = String> + '_ {
    text.lines()
        .filter(|line| !line.starts_with(NOTE))
        .filter_map(|line| line.strip_suffix(RULE_END))
        .map(|written| written.replace(ESCAPED_SPACE, " "))
}

fn inside(root: &Path, written: &str) -> Option<String> {
    let base = normal(root)?;
    let full = normal(&root.join(written))?;
    full.strip_prefix(base.as_slice()).map(|rest| rest.join("/"))
}

fn normal(path: &Path) -> Option<Vec<String>> {
    let mut kept = Vec::new();
    for component in path.components() {
        match component {
            Component::ParentDir => {
                kept.pop()?;
            }
            part => kept.push(part.as_os_str().to_string_lossy().into_owned()),
        }
    }
    Some(kept)
}
