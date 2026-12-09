use std::collections::BTreeSet;
use std::error::Error;

use hypha_domain::answers::Code;
use hypha_domain::policy::{
    KEYS, Key, PREFIX, Policy, RETIRED, USUAL, Unit, assignment, named, numbered, policy, retired, seconds, stale,
};
use hypha_domain::render::policy::listed;

fn settings(pairs: &[(&str, &str)]) -> Vec<(String, String)> {
    pairs
        .iter()
        .map(|(name, value)| ((*name).to_owned(), (*value).to_owned()))
        .collect()
}

#[test]
fn the_defaults_are_the_limits_the_scheduler_always_had() {
    assert_eq!(Policy::default(), USUAL);
    assert_eq!((USUAL.reviews, USUAL.attempts, USUAL.silent), (2, 2, 3));
    assert_eq!((USUAL.tidy_at, USUAL.tasks), (5, 3));
    assert_eq!(
        KEYS.map(|key| key.limit().name),
        ["reviews", "attempts", "silent", "tidy_at", "tasks", "overview"]
    );
}

#[test]
fn each_key_has_one_name_a_meaning_a_unit_and_bounds_that_hold_its_default() {
    let names: BTreeSet<&str> = KEYS.iter().map(|key| key.limit().name).collect();
    assert_eq!(names.len(), KEYS.len());
    for key in KEYS {
        let limit = key.limit();
        assert_eq!(limit.key, key);
        assert!(!limit.summary.is_empty(), "{}", limit.name);
        assert!(limit.least <= limit.most, "{}", limit.name);
        assert!(limit.admits(limit.usual()), "{}", limit.name);
        assert!(!limit.admits(limit.most + 1), "{}", limit.name);
        assert_eq!(limit.stored(), format!("{PREFIX}{}", limit.name));
        assert_eq!(named(limit.name), Ok(limit));
    }
    let seconds = KEYS.iter().filter(|key| key.limit().unit == Unit::Seconds).count();
    assert_eq!((seconds, KEYS.len() - seconds), (0, 6));
    assert_eq!((Unit::Count.name(), Unit::Seconds.name()), ("count", "seconds"));
}

#[test]
fn a_key_reads_and_writes_its_own_field_only() {
    for (index, key) in KEYS.iter().enumerate() {
        let changed = USUAL.with(*key, index + 1);
        for other in KEYS {
            let expected = if other == *key { index + 1 } else { USUAL.get(other) };
            assert_eq!(changed.get(other), expected, "{key:?} {other:?}");
        }
    }
}

#[test]
fn a_project_without_settings_has_the_usual_policy_and_only_stored_keys_change_it() {
    assert_eq!(policy(&[]), USUAL);
    let made = policy(&settings(&[
        ("policy.reviews", "3"),
        ("policy.silent", "7"),
        ("reviews", "9"),
    ]));
    assert_eq!(made, USUAL.with(Key::Reviews, 3).with(Key::Silent, 7));
}

#[test]
fn a_stored_value_that_is_no_number_or_out_of_bounds_reads_as_the_default() {
    let made = policy(&settings(&[
        ("policy.reviews", "many"),
        ("policy.attempts", "0"),
        ("policy.tasks", "11"),
        ("policy.silent", "0"),
        ("policy.nothing", "4"),
    ]));
    assert_eq!(made, USUAL);
}

#[test]
fn a_key_and_value_make_an_assignment_that_holds_the_bounds() {
    assert_eq!(assignment("reviews=3"), Ok((Key::Reviews, 3)));
    assert_eq!(assignment(" tidy_at = 12 "), Ok((Key::TidyAt, 12)));
    assert_eq!(assignment("reviews=0"), Ok((Key::Reviews, 0)));
    assert_eq!(assignment("reviews=10"), Ok((Key::Reviews, 10)));
}

#[test]
fn a_bad_assignment_names_the_fix() {
    let unknown = "no policy key \"reviewz\": use one of reviews, attempts, silent, tidy_at, tasks, overview";
    let fixed =
        "plan_seconds is no policy key any more: use one of reviews, attempts, silent, tidy_at, tasks, overview";
    let cases = [
        ("reviews", "\"reviews\" sets no key: write key=value, like reviews=3"),
        ("reviewz=3", unknown),
        (
            "reviews=11",
            "reviews=11 is not allowed: write a whole number from 0 to 10 (count)",
        ),
        (
            "attempts=0",
            "attempts=0 is not allowed: write a whole number from 1 to 10 (count)",
        ),
        ("plan_seconds=-1", fixed),
        (
            "tidied=7",
            "tidied is no policy key any more: use one of reviews, attempts, silent, tidy_at, tasks, overview",
        ),
        (
            "tasks=two",
            "tasks=two is not allowed: write a whole number from 1 to 10 (count)",
        ),
    ];
    for (text, message) in cases {
        let failure = assignment(text).err();
        assert_eq!(
            failure.as_ref().map(|failure| failure.code),
            Some(Code::Argument),
            "{text}"
        );
        assert_eq!(
            failure.map(|failure| failure.message),
            Some(message.to_owned()),
            "{text}"
        );
    }
}

#[test]
fn a_count_of_seconds_becomes_a_span_that_saturates() {
    assert_eq!(seconds(600), 600);
    assert_eq!(seconds(usize::MAX), i64::MAX);
}

#[test]
fn a_text_has_each_key_in_braces_filled_with_its_value() {
    let wanted = USUAL.with(Key::Tasks, 5).with(Key::TidyAt, 8);
    assert_eq!(
        numbered(
            "add at most {tasks}, tidy from {tidy_at}, change {tidied}, {tasks} again, {unknown}",
            &wanted
        ),
        "add at most 5, tidy from 8, change 20, 5 again, {unknown}"
    );
    assert_eq!(numbered("plain", &wanted), "plain");
}

#[test]
fn the_list_shows_each_key_with_its_value_default_unit_bounds_and_meaning() -> Result<(), Box<dyn Error>> {
    let shown = listed(&USUAL.with(Key::Reviews, 3));
    let lines: Vec<&str> = shown.lines().collect();
    assert_eq!(lines.len(), KEYS.len() + 1);
    assert_eq!(
        lines.first().copied(),
        Some(
            "POLICY     reviews 3 count · default 2 · 0 to 10 · review runs a finding gets before it stays unverified"
        )
    );
    let last = lines.get(KEYS.len() - 1).ok_or("no last key")?;
    assert_eq!(
        *last,
        "           overview 0 count · default 0 · 0 to 1000 · runs after which a tidy run writes the summary of the \
         whole project anew; 0: never"
    );
    assert_eq!(
        lines.last().copied(),
        Some(
            "CHANGE     hypha policy --set <key>=<value> changes a limit, hypha policy --reset <key> returns it to \
             its default"
        )
    );
    Ok(())
}

#[test]
fn a_key_that_was_taken_out_is_ignored_when_read_and_found_stale_so_that_a_write_can_drop_it() {
    for name in RETIRED {
        assert!(retired(name));
        assert!(
            !KEYS.iter().any(|key| key.limit().name == name),
            "{name} is a key again"
        );
        let stored = format!("{PREFIX}{name}");
        let found = settings(&[(stored.as_str(), "7"), ("policy.reviews", "3"), ("drive.agents", "2")]);
        assert_eq!(policy(&found), Policy { reviews: 3, ..USUAL });
        assert_eq!(stale(&found), [stored]);
    }
    assert!(!retired("reviews"));
    assert_eq!(
        stale(&settings(&[("policy.reviews", "3"), ("model", "x")])),
        Vec::<String>::new()
    );
}
