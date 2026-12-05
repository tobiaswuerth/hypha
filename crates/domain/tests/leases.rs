use std::error::Error;

use hypha_domain::answers::Code;
use hypha_domain::leases::{RUN_GRACE_SECONDS, lease_until, run_end};

#[test]
fn a_claim_by_hand_lasts_as_long_as_its_lease() {
    assert_eq!(lease_until(1_000, 3_600, None), 4_600);
    assert_eq!(lease_until(i64::MAX, 3_600, None), i64::MAX);
}

#[test]
fn a_claim_of_a_run_lasts_until_its_end_and_the_grace_whatever_the_lease() {
    let end = 1_000 + 300;
    assert_eq!(lease_until(1_000, 3_600, Some(end)), end + RUN_GRACE_SECONDS);
    assert_eq!(lease_until(1_200, 900, Some(end)), end + RUN_GRACE_SECONDS);
    assert_eq!(lease_until(i64::MAX, 900, Some(i64::MAX)), i64::MAX);
}

#[test]
fn the_end_of_a_run_is_read_from_whole_seconds() -> Result<(), Box<dyn Error>> {
    assert_eq!(run_end(None)?, None);
    assert_eq!(run_end(Some(""))?, None);
    assert_eq!(run_end(Some("1300"))?, Some(1_300));
    Ok(())
}

#[test]
fn an_end_that_is_no_time_is_refused_with_the_fix() {
    for wrong in ["soon", "-5", "0", "12.5", "1 300"] {
        let failure = run_end(Some(wrong))
            .err()
            .map(|failure| (failure.code, failure.message));
        assert_eq!(
            failure,
            Some((
                Code::Argument,
                format!(
                    "HYPHA_RUN_END is {wrong:?}, which is no time: leave it unset, or set it to the second a run ends \
                     at, as hypha work does"
                )
            )),
            "{wrong}"
        );
    }
}
