use hypha_domain::health::{JOURNAL, LEAST_SQLITE, Observation, concerns, dotted, within};

const STORE: &str = "C:\\work\\project\\.hypha\\store.db";

fn sound() -> Observation {
    Observation {
        sqlite: LEAST_SQLITE,
        journal: JOURNAL.to_owned(),
        store: STORE.to_owned(),
        synced: vec!["C:\\Users\\someone\\OneDrive".to_owned()],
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
    assert_eq!(found.len(), 1);
    assert!(found[0].starts_with("SQLite 3.49.1 is older than 3.51.3:"));
}

#[test]
fn another_journal_mode_is_named() {
    let found = concerns(&Observation {
        journal: "delete".to_owned(),
        ..sound()
    });
    assert_eq!(found.len(), 1);
    assert!(found[0].starts_with("The store's journal mode is delete, not wal:"));
}

#[test]
fn a_store_in_a_synced_folder_names_the_folder() {
    let found = concerns(&Observation {
        synced: vec!["c:/WORK/".to_owned()],
        ..sound()
    });
    assert_eq!(found.len(), 1);
    assert!(found[0].starts_with("The store lies in the synced folder c:/WORK/:"));
}

#[test]
fn every_concern_is_reported_at_once() {
    let unsound = Observation {
        sqlite: 3_049_001,
        journal: "delete".to_owned(),
        synced: vec!["C:\\work".to_owned()],
        ..sound()
    };
    assert_eq!(concerns(&unsound).len(), 3);
}

#[test]
fn a_version_number_reads_as_sqlite_writes_it() {
    assert_eq!(dotted(3_054_001), "3.54.1");
    assert_eq!(dotted(LEAST_SQLITE), "3.51.3");
}

#[test]
fn a_path_is_within_its_folder_whatever_the_case_and_the_slashes() {
    assert!(within("C:\\Work\\project\\store.db", "c:/work/"));
    assert!(within("/home/someone/project", "/home/someone/project"));
}

#[test]
fn a_path_is_not_within_a_folder_that_only_shares_its_first_letters() {
    assert!(!within("C:\\work-other\\store.db", "C:\\work"));
    assert!(!within("C:\\work\\store.db", ""));
}
