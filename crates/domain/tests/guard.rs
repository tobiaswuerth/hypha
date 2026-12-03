use hypha_domain::guard::{Held, QUIET_SECONDS, edit, stop};
use hypha_domain::kinds::Kind;
use hypha_domain::ranking::GRACE_SECONDS;
use hypha_domain::statuses::Status;
use hypha_domain::values::{Claim, Node};

const NOW: i64 = 100_000;

fn held(id: &str, title: &str, taken_at: i64, lease_until: i64, saved: Option<i64>) -> Held {
    let claim = Claim {
        owner: "a".to_owned(),
        session: 0,
        lease_until,
        taken_at,
    };
    let task = Node {
        status: Status::Claimed,
        claim: Some(claim),
        ..Node::new(id, Kind::Task, title)
    };
    Held { task, saved }
}

#[test]
fn an_edit_passes_while_the_agent_holds_a_live_claim() {
    let live = held("t-0001", "Parse tables", NOW - 60, NOW + 600, None);
    assert_eq!(edit("a", &[live], NOW), None);
    let in_grace = held("t-0001", "Parse tables", NOW - 1_000, NOW - GRACE_SECONDS + 1, None);
    let lapsed = held("t-0002", "Parse spans", NOW - 7_200, NOW - 3_600, None);
    assert_eq!(edit("a", &[lapsed, in_grace], NOW), None);
}

#[test]
fn an_edit_without_a_claim_is_refused_with_the_call_that_takes_one() {
    assert_eq!(
        edit("a", &[], NOW),
        Some("a holds no claimed task: take one with hypha next --claim before you edit".to_owned())
    );
}

#[test]
fn an_edit_on_a_claim_whose_lease_ran_out_is_refused_until_a_checkpoint_renews_it() {
    let lapsed = held("t-0001", "Parse tables", NOW - 7_200, NOW - 1_800, Some(NOW - 3_600));
    assert_eq!(
        edit("a", &[lapsed], NOW),
        Some(
            "the lease of a's claim on t-0001 ran out 30 min ago: hypha checkpoint --task t-0001 --done \"<what is \
             done>\" renews it, then edit"
                .to_owned()
        )
    );
}

#[test]
fn a_stop_passes_without_a_claim_or_when_every_claim_was_saved_lately() {
    assert_eq!(stop("a", &[], NOW), None);
    let fresh = held("t-0001", "Parse tables", NOW - QUIET_SECONDS + 1, NOW + 600, None);
    let saved = held("t-0002", "Parse spans", NOW - 7_200, NOW + 600, Some(NOW - 60));
    let taken_since = held("t-0003", "Parse rows", NOW - 120, NOW + 600, Some(NOW - 7_200));
    assert_eq!(stop("a", &[fresh, saved, taken_since], NOW), None);
}

#[test]
fn a_stop_after_quiet_minutes_asks_for_a_checkpoint_or_a_conclusion_of_each_quiet_claim() {
    let never = held("t-0001", "Parse tables", NOW - 900, NOW + 600, None);
    let stale = held(
        "t-0002",
        "Parse spans",
        NOW - 7_200,
        NOW - 7_000,
        Some(NOW - QUIET_SECONDS),
    );
    let saved = held("t-0003", "Parse rows", NOW - 7_200, NOW + 600, Some(NOW - 60));
    let line = |id: &str, title: &str, quiet: &str| {
        format!(
            "a holds {id} \"{title}\" with no checkpoint for {quiet}: save where it stands with hypha checkpoint \
             --task {id} --done \"<what is done>\" --remaining \"<what remains>\", or finish it with hypha conclude \
             --task {id} --finding \"<what you found>\", before you stop"
        )
    };
    assert_eq!(
        stop("a", &[never, stale, saved], NOW),
        Some(format!(
            "{}\n{}",
            line("t-0001", "Parse tables", "15 min"),
            line("t-0002", "Parse spans", "10 min")
        ))
    );
}
