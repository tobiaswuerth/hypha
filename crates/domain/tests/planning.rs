use hypha_domain::jobs::Yield;
use hypha_domain::kinds::Kind;
use hypha_domain::planning::{
    PLAN, Turn, abandoned, closed, extended, fresh, heard, heeded, onlooked, owed, rounds_since, stirred, turn,
    undecided, widened,
};
use hypha_domain::policy::{Key, USUAL};
use hypha_domain::statuses::Status;
use hypha_domain::values::{Change, EVERYONE, HUMAN, Job, Lease, Node, Operation};

const NOW: i64 = 10_000;
const PLAN_SECONDS: i64 = 600;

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
    assert_eq!(
        turn(None, "a", NOW, 12, false, PLAN_SECONDS),
        Turn::Plan(lease("a", until, 12))
    );
    assert_eq!(
        turn(None, "a", NOW, 12, false, 90),
        Turn::Plan(lease("a", NOW + 90, 12))
    );
    let mine = lease("a", NOW + 60, 5);
    assert_eq!(
        turn(Some(&mine), "a", NOW, 12, false, PLAN_SECONDS),
        Turn::Plan(lease("a", until, 5))
    );
}

#[test]
fn a_held_lease_is_busy_and_an_expired_one_is_offered_again_only_after_news() {
    let theirs = lease("b", NOW + 60, 5);
    assert_eq!(
        turn(Some(&theirs), "a", NOW, 12, true, PLAN_SECONDS),
        Turn::Busy(theirs)
    );
    let expired = lease("b", NOW, 5);
    assert_eq!(
        turn(Some(&expired), "a", NOW, 12, true, PLAN_SECONDS),
        Turn::Plan(lease("a", NOW + PLAN_SECONDS, 12))
    );
    assert_eq!(
        turn(Some(&expired), "a", NOW, 12, false, PLAN_SECONDS),
        Turn::Idle(expired.clone())
    );
    assert_eq!(
        turn(Some(&expired), "b", NOW, 12, false, PLAN_SECONDS),
        Turn::Idle(expired)
    );
}

#[test]
fn an_onlooker_sees_a_live_lease_as_busy_whoever_holds_it_and_a_lapsed_one_as_idle_until_news() {
    let human = lease(HUMAN, NOW + 60, 5);
    assert_eq!(onlooked(Some(&human), NOW, true), Some(Turn::Busy(human)));
    let lapsed = lease("b", NOW, 5);
    assert_eq!(onlooked(Some(&lapsed), NOW, false), Some(Turn::Idle(lapsed.clone())));
    assert_eq!(onlooked(Some(&lapsed), NOW, true), None);
    assert_eq!(onlooked(None, NOW, false), None);
}

#[test]
fn news_are_added_goals_questions_findings_decisions_and_hints_and_tasks_handed_back() {
    for entity in ["g-0001", "q-0001", "f-0001", "d-0001"] {
        assert!(fresh(&[change(entity, Operation::Add)]), "{entity}");
    }
    assert!(fresh(&[change("h-0001", Operation::Hint)]));
    assert!(fresh(&[change("t-0001", Operation::Release)]));
    assert!(!fresh(&[change("t-0001", Operation::Conclude)]));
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

#[test]
fn a_round_closes_at_the_latest_change_of_its_planner() {
    let mine = |seq: i64, actor: &str| Change {
        seq,
        actor: actor.to_owned(),
        ..change("t-0001", Operation::Add)
    };
    assert_eq!(closed("a", NOW, 5, &[]), lease("a", NOW, 5));
    assert_eq!(
        closed("a", NOW, 5, &[mine(8, "a"), mine(7, "a"), mine(20, "b")]),
        lease("a", NOW, 8)
    );
    assert_eq!(closed("a", NOW, 9, &[mine(8, "a")]), lease("a", NOW, 9));
}

#[test]
fn a_round_has_seen_no_change_of_another_actor_made_while_it_ran_nor_its_own_changes_after_one() {
    let made = |seq: i64, actor: &str| Change {
        seq,
        actor: actor.to_owned(),
        ..change("t-0001", Operation::Release)
    };
    assert_eq!(
        closed("a", NOW, 5, &[made(9, "a"), made(7, "b"), made(6, "a")]),
        lease("a", NOW, 6)
    );
    assert_eq!(closed("a", NOW, 5, &[made(9, "a"), made(6, "b")]), lease("a", NOW, 5));
}

#[test]
fn a_round_that_goes_on_is_held_for_another_stretch() {
    let held = lease("a", NOW - 5, 5);
    assert_eq!(extended(&held, NOW, PLAN_SECONDS), lease("a", NOW + PLAN_SECONDS, 5));
    assert_eq!(extended(&held, i64::MAX, PLAN_SECONDS).until, i64::MAX);
    assert_eq!(extended(&held, NOW, 90), lease("a", NOW + 90, 5));
}

fn answer(created_seq: i64) -> Node {
    Node {
        created_seq,
        ..Node::new("d-0001", Kind::Decision, "Stream it")
    }
}

fn round(profile: &str, started_seq: i64, ended_at: i64, result: Yield) -> Job {
    Job {
        started_seq,
        ended_at,
        result: result.name().to_owned(),
        ..Job::new("a", profile, "", 100)
    }
}

#[test]
fn an_answer_is_heard_once_a_planning_round_that_began_after_it_has_ended_having_planned() {
    let answered = answer(10);
    let no_lease = None;
    assert!(!heard(&answered, &[round("plan", 9, 160, Yield::Planned)], no_lease));
    assert!(heard(&answered, &[round("plan", 10, 160, Yield::Planned)], no_lease));
    assert!(heard(&answered, &[round("plan", 12, 160, Yield::Unplanned)], no_lease));
    assert!(
        !heard(&answered, &[round("plan", 12, 0, Yield::Planned)], no_lease),
        "it is still running"
    );
    assert!(
        !heard(&answered, &[round("plan", 12, 160, Yield::Silent)], no_lease),
        "it never called Hypha"
    );
    assert!(!heard(&answered, &[round("plan", 12, 160, Yield::Lost)], no_lease));
    assert!(!heard(&answered, &[round("tidy", 12, 160, Yield::Tidied)], no_lease));
}

#[test]
fn where_no_round_ever_ran_an_answer_is_heard_once_the_planning_lease_passed_it() {
    let answered = answer(10);
    assert!(!heard(&answered, &[], None));
    assert!(!heard(&answered, &[], Some(&lease("a", NOW, 9))));
    assert!(heard(&answered, &[], Some(&lease("a", NOW, 10))));
    let silent = round("plan", 12, 160, Yield::Silent);
    assert!(
        !heard(&answered, &[silent], Some(&lease("a", NOW, 40))),
        "once rounds ran, the lease says nothing"
    );
}

fn question(id: &str, to: &str, status: Status) -> Node {
    Node {
        recipient: to.to_owned(),
        status,
        created_seq: 10,
        ..Node::new(id, Kind::Question, "May the agent post codes to the doors?")
    }
}

#[test]
fn a_question_to_the_human_or_to_all_is_undecided_until_a_planning_round_that_began_after_it_has_ended() {
    let asked = [question("q-0001", HUMAN, Status::Open)];
    assert!(undecided(&asked, &[round("plan", 9, 160, Yield::Planned)], None));
    assert!(!undecided(&asked, &[round("plan", 10, 160, Yield::Unplanned)], None));
    let to_all = [question("q-0002", EVERYONE, Status::Open)];
    assert!(undecided(&to_all, &[], Some(&lease("a", NOW, 9))));
    let elsewhere = [
        question("q-0003", "b", Status::Open),
        question("q-0004", HUMAN, Status::Answered),
        question("q-0005", "", Status::Open),
    ];
    assert!(!undecided(&elsewhere, &[], Some(&lease("a", NOW, 9))));
}

#[test]
fn rounds_since_counts_the_planning_rounds_that_began_at_or_after_a_change_and_ended_having_planned() {
    let rounds = [
        round("plan", 9, 160, Yield::Planned),
        round("plan", 10, 160, Yield::Unplanned),
        round("plan", 12, 160, Yield::Planned),
        round("plan", 14, 0, Yield::Planned),
        round("plan", 15, 160, Yield::Silent),
        round("tidy", 16, 160, Yield::Tidied),
    ];
    assert_eq!(rounds_since(10, &rounds), 2);
    assert_eq!(rounds_since(13, &rounds), 0);
}

#[test]
fn a_round_that_added_work_calls_the_next_without_news_and_one_that_added_nothing_only_news_beyond_findings() {
    let found = [change("f-0001", Operation::Add)];
    assert!(!heeded(&[], &[], false), "no round ran yet, and nothing happened");
    assert!(heeded(&[], &found, false), "no round ran yet, and a finding came");
    let empty = round("plan", 1, 160, Yield::Unplanned);
    let mut newer = round("plan", 2, 170, Yield::Planned);
    newer.n = 2;
    assert!(!heeded(core::slice::from_ref(&empty), &found, false));
    assert!(heeded(core::slice::from_ref(&empty), &[], true), "weighty news");
    assert!(
        heeded(&[empty.clone(), newer.clone()], &[], false),
        "the newest round added work"
    );
    newer.n = 0;
    let mut older = empty.clone();
    older.n = 1;
    assert!(
        !heeded(&[older, newer], &found, false),
        "the newest round is the one that added nothing"
    );
    let live = round("plan", 3, 0, Yield::Planned);
    assert!(
        !heeded(core::slice::from_ref(&live), &[], false),
        "a round that has not ended says nothing yet"
    );
    assert!(heeded(&[live], &found, false));
    let silent = round("plan", 4, 160, Yield::Silent);
    assert!(heeded(core::slice::from_ref(&silent), &found, false));
    assert!(!heeded(core::slice::from_ref(&silent), &[], false));
    assert!(heeded(&[silent], &[], true));
    assert!(!heeded(
        &[round("tidy", 1, 160, Yield::Planned), empty.clone()],
        &[],
        false
    ));
    for (id, operation) in [
        ("q-0001", Operation::Add),
        ("g-0001", Operation::Add),
        ("d-0001", Operation::Add),
        ("h-0001", Operation::Hint),
        ("t-0001", Operation::Release),
    ] {
        let news = [change(id, operation)];
        assert!(stirred(&news), "{id}");
        assert!(heeded(core::slice::from_ref(&empty), &news, false), "{id}");
    }
    assert!(!stirred(&found));
    assert!(fresh(&found));
    assert!(!stirred(&[change("t-0001", Operation::Add)]));
}

#[test]
fn a_settled_goal_is_owed_a_round_when_it_changed_after_the_last_round_saw_it_and_one_more_after_that() {
    let first = round("plan", 12, 160, Yield::Unplanned);
    let second = round("plan", 14, 170, Yield::Unplanned);
    assert!(owed(11, 10, &[]), "it settled after the last round saw the graph");
    assert!(!owed(10, 10, &[]), "the last round saw it settled");
    assert!(
        owed(11, 13, core::slice::from_ref(&first)),
        "one round left it as it was"
    );
    assert!(!owed(11, 15, &[first, second]), "two rounds left it");
}

#[test]
fn a_round_may_add_as_many_tasks_as_agents_work_at_once_when_that_is_more_than_the_policy_says() {
    assert_eq!(widened(USUAL, 5).tasks, 5);
    assert_eq!(widened(USUAL, 1).tasks, USUAL.tasks);
    let wide = USUAL.with(Key::Tasks, 8);
    assert_eq!(widened(wide, 5), wide);
}
