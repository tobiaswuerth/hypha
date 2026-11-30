use std::collections::BTreeSet;

use toml::{Table, Value};

use crate::shape::Violation;
use crate::workspace::{MANIFEST, Member, Workspace};

pub const INHERITED: [&str; 4] = ["version", "edition", "rust-version", "publish"];
pub const SECTIONS: [&str; 3] = ["dependencies", "dev-dependencies", "build-dependencies"];
pub const TESTKIT: &str = "hypha-testkit";
pub const TESTED: &str = "dev-dependencies";
pub const LAYERS: [&str; 3] = ["workspace", "metadata", "layers"];

#[must_use]
pub fn check(workspace: &Workspace) -> Vec<Violation> {
    match workspace.manifest.parse::<Table>() {
        Ok(root) => {
            let members = workspace.members.iter().flat_map(|member| inspect(&root, member));
            listed(&root, workspace).into_iter().chain(members).collect()
        }
        Err(error) => vec![violation(MANIFEST, format!("is no TOML: {}", error.message()))],
    }
}

fn listed(root: &Table, workspace: &Workspace) -> Vec<Violation> {
    let members: BTreeSet<&str> = strings(at(root, &["workspace", "members"])).into_iter().collect();
    let folders: BTreeSet<&str> = workspace.members.iter().map(|member| member.folder.as_str()).collect();
    let stray = members.symmetric_difference(&folders).map(|folder| {
        let problem = format!(
            "{folder} is a member or a folder, not both: \
             the members of the workspace are xtask and every folder of crates/"
        );
        violation(MANIFEST, problem)
    });
    stray.collect()
}

fn inspect(root: &Table, member: &Member) -> Vec<Violation> {
    let path = format!("{}/{MANIFEST}", member.folder);
    let Ok(manifest) = member.manifest.parse::<Table>() else {
        return vec![violation(&path, "is no TOML".to_owned())];
    };
    let name = at(&manifest, &["package", "name"])
        .and_then(Value::as_str)
        .unwrap_or_default();
    let row = at(root, &LAYERS).and_then(|layers| layers.get(name));
    let allowed = strings(row);
    let mut found = Vec::new();
    if row.is_none() {
        found.push(violation(
            &path,
            format!("{name} has no row in [workspace.metadata.layers] of {MANIFEST}: add it"),
        ));
    }
    for field in INHERITED
        .iter()
        .filter(|field| !inherits(at(&manifest, &["package", field])))
    {
        let problem = format!("does not take {field} from the workspace: write `{field}.workspace = true`");
        found.push(violation(&path, problem));
    }
    if !inherits(manifest.get("lints")) {
        found.push(violation(
            &path,
            "does not take its lints from the workspace: add `[lints]` with `workspace = true`".to_owned(),
        ));
    }
    for section in SECTIONS {
        for (dependency, value) in manifest.get(section).and_then(Value::as_table).into_iter().flatten() {
            found.extend(
                depends(name, section, dependency, value, &allowed)
                    .into_iter()
                    .map(|problem| violation(&path, problem)),
            );
        }
    }
    found
}

fn depends(name: &str, section: &str, dependency: &str, value: &Value, allowed: &[&str]) -> Vec<String> {
    let unlisted = (!allowed.contains(&dependency)).then(|| {
        format!(
            "{name} depends on {dependency}, which its row in [workspace.metadata.layers] does not name: \
             use what the row names, or ask the maintainer to extend the row"
        )
    });
    let own = (!inherits(Some(value))).then(|| {
        format!(
            "specifies {dependency} itself: write `{dependency} = {{ workspace = true }}` \
             and specify it in [workspace.dependencies]"
        )
    });
    let shipped = (dependency == TESTKIT && section != TESTED)
        .then(|| format!("ships {TESTKIT}, which is for tests alone: move it under [{TESTED}]"));
    unlisted.into_iter().chain(own).chain(shipped).collect()
}

fn inherits(value: Option<&Value>) -> bool {
    value.and_then(|value| value.get("workspace")).and_then(Value::as_bool) == Some(true)
}

fn strings(value: Option<&Value>) -> Vec<&str> {
    value
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .collect()
}

fn at<'table>(table: &'table Table, path: &[&str]) -> Option<&'table Value> {
    let (first, rest) = path.split_first()?;
    rest.iter().try_fold(table.get(*first)?, |value, key| value.get(*key))
}

fn violation(path: &str, problem: String) -> Violation {
    Violation {
        path: path.to_owned(),
        line: 1,
        problem,
    }
}
