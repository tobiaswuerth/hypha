pub const LEAST_SQLITE: i32 = 3_051_003;
pub const JOURNAL: &str = "wal";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Observation {
    pub sqlite: i32,
    pub journal: String,
    pub store: String,
    pub synced: Vec<String>,
}

#[must_use]
pub fn concerns(observation: &Observation) -> Vec<String> {
    let outdated = (observation.sqlite < LEAST_SQLITE).then(|| {
        format!(
            "SQLite {} is older than {}: older versions can corrupt a store that several processes write. \
             Build Hypha with the SQLite it bundles.",
            dotted(observation.sqlite),
            dotted(LEAST_SQLITE)
        )
    });
    let unshared = (observation.journal != JOURNAL).then(|| {
        format!(
            "The store's journal mode is {}, not {JOURNAL}: several processes cannot write it safely. \
             Move the project to a local disk.",
            observation.journal
        )
    });
    let synced = observation
        .synced
        .iter()
        .filter(|folder| within(&observation.store, folder))
        .map(|folder| {
            format!(
                "The store lies in the synced folder {folder}: a sync client can corrupt a database in use. \
                 Move the project out of it."
            )
        });
    outdated.into_iter().chain(unshared).chain(synced).collect()
}

#[must_use]
pub fn dotted(sqlite: i32) -> String {
    format!("{}.{}.{}", sqlite / 1_000_000, sqlite / 1_000 % 1_000, sqlite % 1_000)
}

#[must_use]
pub fn within(path: &str, folder: &str) -> bool {
    let (path, folder) = (folded(path), folded(folder));
    !folder.is_empty() && (path == folder || path.starts_with(&format!("{folder}/")))
}

fn folded(path: &str) -> String {
    path.replace('\\', "/").trim_end_matches('/').to_lowercase()
}
