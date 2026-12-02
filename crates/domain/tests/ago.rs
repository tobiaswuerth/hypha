use hypha_domain::ago::{DAY, HOUR, MINUTE, elapsed, lease, since, span};

#[test]
fn a_span_reads_in_its_largest_whole_unit() {
    let spans = [
        0,
        59,
        MINUTE,
        4 * MINUTE + 59,
        HOUR,
        3 * HOUR + 59 * MINUTE,
        DAY,
        2 * DAY + 23 * HOUR,
    ]
    .map(span);
    assert_eq!(
        spans,
        [
            "under 1 min",
            "under 1 min",
            "1 min",
            "4 min",
            "1 h",
            "3 h",
            "1 d",
            "2 d"
        ]
    );
}

#[test]
fn a_span_below_zero_is_clamped_at_zero() {
    assert_eq!(span(-5 * HOUR), "under 1 min");
}

#[test]
fn time_since_reads_just_now_or_ago() {
    assert_eq!(elapsed(30), "just now");
    assert_eq!(elapsed(4 * MINUTE), "4 min ago");
    assert_eq!(since(1_000, 1_000 + 3 * HOUR), "3 h ago");
    assert_eq!(since(1_000, 1_000 + 2 * DAY), "2 d ago");
}

#[test]
fn a_time_in_the_future_reads_as_just_now() {
    assert_eq!(since(5_000, 1_000), "just now");
    assert_eq!(since(i64::MAX, i64::MIN), "just now");
}

#[test]
fn a_lease_reads_as_time_left_or_time_since_it_expired() {
    let now = 10_000;
    assert_eq!(lease(now + 15 * MINUTE, now), "15 min left");
    assert_eq!(lease(now + 15 * MINUTE - 1, now), "14 min left");
    assert_eq!(lease(now + 30, now), "under 1 min left");
    assert_eq!(lease(now, now), "expired just now");
    assert_eq!(lease(now - 5 * MINUTE, now), "expired 5 min ago");
    assert_eq!(lease(i64::MIN, i64::MAX), "expired 106751991167300 d ago");
}
