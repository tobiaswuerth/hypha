use toml::{Table, Value};

use crate::manifests::at;
use crate::scan::numbered;
use crate::shape::Violation;
use crate::workspace::{CONFIG, MANIFEST, Workspace};

pub const LINTED: [&str; 2] = ["workspace", "lints"];
pub const LINTS: &str = r#"[workspace.lints.rust]
unsafe_code = "forbid"
warnings = { level = "deny", priority = -1 }

[workspace.lints.clippy]
all = { level = "deny", priority = -1 }
pedantic = { level = "deny", priority = -1 }
as_conversions = "deny"
dbg_macro = "deny"
exit = "deny"
expect_used = "deny"
indexing_slicing = "deny"
mem_forget = "deny"
panic = "deny"
print_stderr = "deny"
print_stdout = "deny"
string_slice = "deny"
todo = "deny"
unimplemented = "deny"
unreachable = "deny"
unwrap_used = "deny"
missing_errors_doc = "allow"
"#;
pub const RELEASED: [&str; 3] = [PROFILES, "release", OVERFLOW];
pub const PROFILES: &str = "profile";
pub const OVERFLOW: &str = "overflow-checks";
pub const ALIASED: [&str; 2] = ["alias", "xtask"];
pub const ALIAS: &str = "run --quiet --locked --package xtask --";
pub const LINKED: [&str; 3] = ["target", "x86_64-pc-windows-msvc", "rustflags"];
pub const LINKS: &str = "[target.x86_64-pc-windows-msvc]\nrustflags = [\"-C\", \"target-feature=+crt-static\"]\n";
pub const LOOSENING: [&str; 2] = ["rustflags", "clippy_conf_dir"];
pub const ALLOWING: &str = "-A";
pub const FLAGS: [&str; 2] = ["--allow", "--cap-lints"];
pub const SEPARATORS: &str = "\"',.=[]";
pub const STEERING: [&str; 4] = ["RUSTFLAGS", "CLIPPY_CONF_DIR", "CARGO_ALIAS_", "OVERFLOW_CHECKS"];

#[must_use]
pub fn check(root: &Table, workspace: &Workspace) -> Vec<Violation> {
    let approved = LINTS.parse::<Table>().unwrap_or_default();
    let config = workspace.config.parse::<Table>().unwrap_or_default();
    let mut found = Vec::new();
    if at(root, &LINTED) != at(&approved, &LINTED) {
        found.push(violation(
            MANIFEST,
            1,
            "the lint table differs from the one the maintainer approved: undo the change, \
             or ask the maintainer to change the table and xtask's copy together"
                .to_owned(),
        ));
    }
    if at(root, &RELEASED).is_none() {
        found.push(violation(
            MANIFEST,
            1,
            "the release build wraps on overflow where the tested build panics: \
             set overflow-checks = true under [profile.release]"
                .to_owned(),
        ));
    }
    found.extend(overflowing(MANIFEST, root));
    found.extend(overflowing(CONFIG, &config));
    if at(&config, &ALIASED).and_then(Value::as_str) != Some(ALIAS) {
        found.push(violation(
            CONFIG,
            1,
            format!(
                "the xtask alias is not `{ALIAS}`, and without --locked cargo rewrites a stale Cargo.lock \
                 before the gate checks it: write xtask = \"{ALIAS}\" under [alias]"
            ),
        ));
    }
    if at(&config, &LINKED) != at(&LINKS.parse::<Table>().unwrap_or_default(), &LINKED) {
        found.push(violation(
            CONFIG,
            1,
            format!(
                "hypha.exe does not hold its C runtime, so it starts only on a Windows that has the Visual C++ \
                 runtime: write {}",
                LINKS.trim_end().replace('\n', " and under it ")
            ),
        ));
    }
    let linked = linked(&workspace.config);
    let flags = numbered(&workspace.config)
        .filter(|(number, _)| Some(*number) != linked)
        .flat_map(|(number, line)| {
            line.split(|character: char| character.is_whitespace() || SEPARATORS.contains(character))
                .filter(|word| loosens(word))
                .map(move |word| {
                    let problem =
                        format!("{word} can loosen the lint table for every build: remove it, or ask the maintainer");
                    violation(CONFIG, number, problem)
                })
        });
    found.extend(flags);
    found.extend(workspace.clippy_files.iter().map(|path| {
        violation(
            path,
            1,
            "configures clippy beside the lint table: delete it, or ask the maintainer to change the table".to_owned(),
        )
    }));
    found.extend(workspace.cargo_files.iter().map(|path| {
        violation(
            path,
            1,
            format!(
                "configures cargo beside {CONFIG}, out of the gate's sight: move what it holds there, and delete it"
            ),
        )
    }));
    found
}

#[must_use]
pub fn steers(name: &str) -> bool {
    let name = name.to_ascii_uppercase();
    STEERING.iter().any(|steering| name.contains(steering))
}

#[must_use]
pub fn environment(variables: &[(String, String)]) -> Vec<String> {
    let mut found: Vec<String> = variables
        .iter()
        .filter(|(name, value)| steers(name) && !value.trim().is_empty())
        .map(|(name, _)| {
            format!(
                "{name} is set, and it can loosen the lint table or the tested build: \
                 unset it for the gate, or ask the maintainer"
            )
        })
        .collect();
    found.sort_unstable();
    found
}

fn overflowing(path: &str, table: &Table) -> Vec<Violation> {
    let profiles = table.get(PROFILES).and_then(Value::as_table);
    let places = profiles.into_iter().flat_map(|profiles| unchecked(profiles, PROFILES));
    places
        .map(|place| {
            let problem = format!(
                "[{place}] turns overflow checks off, so that build wraps where the tested build panics: \
                 set overflow-checks = true"
            );
            violation(path, 1, problem)
        })
        .collect()
}

fn unchecked(table: &Table, place: &str) -> Vec<String> {
    let mut found = Vec::new();
    for (key, value) in table {
        match value {
            Value::Table(inner) => found.extend(unchecked(inner, &format!("{place}.{key}"))),
            checks if key == OVERFLOW && checks.as_bool() != Some(true) => found.push(place.to_owned()),
            _ => {}
        }
    }
    found
}

fn linked(config: &str) -> Option<usize> {
    let written: Vec<&str> = config.lines().map(str::trim).collect();
    let approved: Vec<&str> = LINKS.lines().collect();
    let first = written.windows(approved.len()).position(|window| window == approved)?;
    Some(first + approved.len())
}

fn loosens(word: &str) -> bool {
    let lower = word.to_lowercase();
    word.starts_with(ALLOWING) || FLAGS.contains(&word) || LOOSENING.iter().any(|loosening| lower.contains(loosening))
}

fn violation(path: &str, line: usize, problem: String) -> Violation {
    Violation {
        path: path.to_owned(),
        line,
        problem,
    }
}
