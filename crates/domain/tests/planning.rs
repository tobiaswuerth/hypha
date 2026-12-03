use hypha_domain::planning::{PLAN, PLAN_SECONDS, Turn, abandoned, fresh, turn};
use hypha_domain::values::{Change, Lease, Operation};

const NOW: i64 = 10_000;

fn lease(owner: &str, until: i64, seq: i64) -> Lease {
    Lease {
        name: PLAN.to_owned(),
        owner: owner.to_owned(),
        until,
        seq,
    }
}

fn change(entity: &str, operation: Operation) -> Change {
    Change {
        seq: 9,
        at: NOW,
        actor: "b".to_owned(),
        entity: entity.to_owned(),
        operation,
        detail: String::new(),
    }
}

#[test]
fn a_free_lease_is_taken_and_the_planner_keeps_its_round() {
    let until = NOW + PLAN_SECONDS;
    assert_eq!(turn(None, "a", NOW, 12, false), Turn::Plan(lease("a", until, 12)));
    let mine = lease("a", NOW + 60, 5);
    assert_eq!(turn(Some(&mine), "a", NOW, 12, false), Turn::Plan(lease("a", until, 5)));
}

#[test]
fn a_held_lease_is_busy_and_an_expired_one_is_offered_again_only_after_news() {
    let theirs = lease("b", NOW + 60, 5);
    assert_eq!(turn(Some(&theirs), "a", NOW, 12, true), Turn::Busy(theirs));
    let expired = lease("b", NOW, 5);
    assert_eq!(
        turn(Some(&expired), "a", NOW, 12, true),
        Turn::Plan(lease("a", NOW + PLAN_SECONDS, 12))
    );
    assert_eq!(turn(Some(&expired), "a", NOW, 12, false), Turn::Idle(expired.clone()));
    assert_eq!(turn(Some(&expired), "b", NOW, 12, false), Turn::Idle(expired));
}

#[test]
fn news_are_added_goals_questions_findings_and_hints() {
    for entity in ["g-0001", "q-0001", "f-0001"] {
        assert!(fresh(&[change(entity, Operation::Add)]), "{entity}");
    }
    assert!(fresh(&[change("h-0001", Operation::Hint)]));
    assert!(!fresh(&[change("t-0001", Operation::Add)]));
    assert!(!fresh(&[change("f-0001", Operation::Edit)]));
    assert!(!fresh(&[change("zz", Operation::Add)]));
    assert!(!fresh(&[]));
}

#[test]
fn a_round_is_abandoned_when_its_planner_recorded_nothing_since_it_took_the_lease() {
    let round = lease("b", NOW + 60, 5);
    assert!(abandoned(&round, &[]));
    let others = Change {
        actor: "a".to_owned(),
        ..change("g-0001", Operation::Add)
    };
    assert!(abandoned(&round, &[others]));
    assert!(!abandoned(&round, &[change("t-0001", Operation::Add)]));
}
