use std::collections::BTreeSet;

use hypha_domain::limits::{FIXED, IDLE_SECONDS, LONG_SECONDS, PLAN_SECONDS, PROOF_SECONDS, SUMMARY_AFTER, TIDIED};
use hypha_domain::policy::{KEYS, RETIRED, Unit, seconds};

#[test]
fn the_limits_that_are_no_policy_keys_any_more_are_fixed_values_with_their_meaning() {
    let told: Vec<(&str, usize, &str)> = FIXED
        .iter()
        .map(|fixed| (fixed.name, fixed.value, fixed.unit.name()))
        .collect();
    assert_eq!(
        told,
        [
            ("tidied", 20, "count"),
            ("summary_after", 10, "count"),
            ("idle_seconds", 86_400, "seconds"),
            ("long_seconds", 7_200, "seconds"),
            ("plan_seconds", 600, "seconds"),
            ("proof_seconds", 60, "seconds"),
        ]
    );
    assert!(FIXED.iter().all(|fixed| !fixed.meaning.is_empty()));
    assert_eq!(
        [
            TIDIED,
            SUMMARY_AFTER,
            IDLE_SECONDS,
            LONG_SECONDS,
            PLAN_SECONDS,
            PROOF_SECONDS
        ],
        FIXED
    );
}

#[test]
fn every_fixed_limit_and_every_other_key_that_was_taken_out_is_retired_and_no_key_is_both() {
    let retired: BTreeSet<&str> = RETIRED.into_iter().collect();
    for fixed in FIXED {
        assert!(retired.contains(fixed.name), "{} is not retired", fixed.name);
    }
    for key in KEYS {
        assert!(!retired.contains(key.limit().name), "{} is retired", key.limit().name);
    }
    assert_eq!(
        retired.len(),
        FIXED.len() + 2,
        "obstacles and decisions are gone without a fixed value"
    );
}

#[test]
fn a_fixed_limit_in_seconds_reads_as_a_span_that_saturates() {
    assert_eq!(PLAN_SECONDS.seconds(), 600);
    assert_eq!(PLAN_SECONDS.unit, Unit::Seconds);
    assert_eq!(seconds(PLAN_SECONDS.value), PLAN_SECONDS.seconds());
}
