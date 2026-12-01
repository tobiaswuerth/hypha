mod common;

use common::{problems, sound};
use xtask::lessons::LESSONS;

const CLOCK: &str = "a clock in a test, which passes or fails by the machine and its load: pass the time in as a \
                     value, or wait for the outcome (join the thread, wait on the child)";
const HASHED: &str = "a hashed collection, which iterates in an order that changes from run to run: use a BTreeMap \
                      or a BTreeSet";

fn app(path: &str, text: &str) -> Vec<String> {
    problems(&sound(&[(path, text)], &[]))
}

#[test]
fn a_test_reads_no_clock_and_sleeps_for_no_while() {
    for clocked in [
        "use std::time::Duration;\n",
        "\nlet start = Instant::now();\n",
        "\n\nlet now = SystemTime::now();\n",
        "\n\n\nstd::thread::sleep(pause);\n",
        "use std::{thread, time};\n",
        "\ntokio::time::sleep(core::time::Duration::from_millis(50)).await;\n",
        "\nlet started = tokio::time::Instant::now();\n",
    ] {
        let line = clocked.lines().count();
        assert_eq!(
            app("tests/one.rs", clocked),
            [format!("crates/app/tests/one.rs:{line}: {CLOCK}")]
        );
    }
}

#[test]
fn a_sleep_imported_in_a_group_is_seen_where_it_is_imported_and_called() {
    let grouped = "use core::time::Duration;\nuse std::thread::{sleep, spawn};\n\n\
                   fn waits() {\n    sleep(Duration::from_millis(20));\n}\n";
    assert_eq!(
        app("tests/one.rs", grouped),
        [2, 5].map(|line| format!("crates/app/tests/one.rs:{line}: {CLOCK}"))
    );
}

#[test]
fn a_clock_named_in_a_string_or_in_the_code_is_no_lesson_for_the_tests() {
    assert_eq!(
        app("tests/one.rs", "const NAME: &str = \"Instant\";\n"),
        Vec::<String>::new()
    );
    assert_eq!(
        app(
            "tests/one.rs",
            "fn sleeps_soundly() -> core::time::Duration {\n    asleep()\n}\n"
        ),
        Vec::<String>::new()
    );
    assert_eq!(
        app("src/lib.rs", "pub fn sleep(start: u8) -> u8 {\n    start\n}\n"),
        Vec::<String>::new()
    );
}

#[test]
fn a_hashed_collection_iterates_in_no_order_in_code_or_in_tests() {
    for path in ["src/lib.rs", "tests/one.rs"] {
        assert_eq!(
            app(
                path,
                "use std::collections::{BTreeMap, HashMap};\n\npub type Seen = HashSet<u8>;\n"
            ),
            [1, 3].map(|line| format!("crates/app/{path}:{line}: {HASHED}"))
        );
    }
    assert_eq!(
        app(
            "src/lib.rs",
            "use std::collections::BTreeMap;\npub type HashMapped = BTreeMap<u8, u8>;\n"
        ),
        Vec::<String>::new()
    );
}

#[test]
fn every_lesson_says_its_scope_its_cause_and_its_fix() {
    for lesson in LESSONS {
        assert_ne!(lesson.scopes, [""; 0]);
        assert_ne!(lesson.patterns, [""; 0]);
        assert!(lesson.cause.contains(", which "), "{}", lesson.cause);
        assert_ne!(lesson.fix, "");
    }
}
