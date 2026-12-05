use hypha_domain::marks::gone;
use hypha_domain::statuses::Status;

#[test]
fn a_retracted_superseded_or_dropped_node_is_gone_and_no_other_is() {
    for status in [Status::Retracted, Status::Superseded, Status::Dropped] {
        assert!(gone(status), "{status}");
    }
    for status in [
        Status::Stated,
        Status::Open,
        Status::Done,
        Status::Verified,
        Status::Claimed,
    ] {
        assert!(!gone(status), "{status}");
    }
}
