pub const LEAST_SQLITE: i32 = 3_051_003;
pub const JOURNAL: &str = "wal";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Observation {
    pub sqlite: i32,
    pub journal: String,
    pub store: String,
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
    outdated.into_iter().chain(unshared).collect()
}

#[must_use]
pub fn dotted(sqlite: i32) -> String {
    format!("{}.{}.{}", sqlite / 1_000_000, sqlite / 1_000 % 1_000, sqlite % 1_000)
}
