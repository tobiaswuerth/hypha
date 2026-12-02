use hypha_domain::health::{JOURNAL, LEAST_SQLITE, Observation, concerns, dotted};

fn sound() -> Observation {
    Observation {
        sqlite: LEAST_SQLITE,
        journal: JOURNAL.to_owned(),
        store: "/work/project/.hypha/store.db".to_owned(),
    }
}

#[test]
fn a_sound_store_raises_no_concern() {
    assert_eq!(concerns(&sound()), Vec::<String>::new());
}

#[test]
fn an_older_sqlite_is_named_with_the_version_needed() {
    let found = concerns(&Observation {
        sqlite: 3_049_001,
        ..sound()
    });
    assert!(matches!(found.as_slice(), [concern] if concern.starts_with("SQLite 3.49.1 is older than 3.51.3:")));
}

#[test]
fn another_journal_mode_is_named() {
    let found = concerns(&Observation {
        journal: "delete".to_owned(),
        ..sound()
    });
    assert!(
        matches!(found.as_slice(), [concern] if concern.starts_with("The store's journal mode is delete, not wal:"))
    );
}

#[test]
fn every_concern_is_reported_at_once() {
    let unsound = Observation {
        sqlite: 3_049_001,
        journal: "delete".to_owned(),
        ..sound()
    };
    assert_eq!(concerns(&unsound).len(), 2);
}

#[test]
fn a_version_number_reads_as_sqlite_writes_it() {
    assert_eq!(dotted(3_054_001), "3.54.1");
    assert_eq!(dotted(LEAST_SQLITE), "3.51.3");
}
