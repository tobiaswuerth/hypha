use hypha_domain::jobs::Yield;
use hypha_domain::relations::Relation;
use hypha_domain::stuck::{Record, SHAPING_FIELDS, Stall, reshaped, stalled};
use hypha_domain::values::{Change, Job, Link, Operation};

fn run(n: i64, started_seq: i64, result: Yield) -> Job {
    Job {
        n,
        ended_at: 160,
        result: result.name().to_owned(),
        started_seq,
        ended_seq: started_seq + 2,
        ended_n: n,
        ..Job::new("a", "work", "t-1", 100)
    }
}

fn round(n: i64, result: Yield) -> Job {
    Job {
        n,
        ended_at: 200,
        result: result.name().to_owned(),
        ended_n: n,
        ..Job::new("p", "plan", "", 150)
    }
}

fn change(seq: i64, operation: Operation, detail: &str) -> Change {
    Change {
        seq,
        at: 100,
        actor: "p".to_owned(),
        entity: "t-1".to_owned(),
        operation,
        detail: detail.to_owned(),
    }
}

fn link(source: &str, relation: Relation, target: &str, seq: i64) -> Link {
    Link {
        seq,
        ..Link::new(source, relation, target)
    }
}

fn record<'a>(jobs: &'a [Job], history: &'a [Change], links: &'a [Link], rounds: &'a [Job]) -> Record<'a> {
    Record {
        task: "t-1",
        jobs,
        history,
        links,
        rounds,
    }
}

#[test]
fn a_task_is_stuck_once_as_many_runs_as_the_attempts_ended_without_a_result() {
    let jobs = [run(1, 2, Yield::Nothing), run(2, 8, Yield::Returned)];
    let found = stalled(&record(&jobs, &[], &[], &[]), 2);
    assert_eq!(found, Some(Stall { runs: 2, seen: false }));
    let once = [run(1, 2, Yield::Nothing)];
    assert_eq!(stalled(&record(&once, &[], &[], &[]), 2), None);
    assert_eq!(
        stalled(&record(&once, &[], &[], &[]), 1).map(|stall| stall.runs),
        Some(1)
    );
    assert_eq!(stalled(&record(&[], &[], &[], &[]), 1), None);
}

#[test]
fn only_a_run_of_the_task_that_ended_without_a_result_counts() {
    let elsewhere = Job {
        node: "t-2".to_owned(),
        ..run(3, 2, Yield::Nothing)
    };
    let running = Job {
        ended_at: 0,
        ..run(4, 2, Yield::Nothing)
    };
    let jobs = [
        run(1, 2, Yield::Concluded),
        run(2, 4, Yield::Lost),
        run(5, 6, Yield::Silent),
        elsewhere,
        running,
        run(6, 8, Yield::Nothing),
    ];
    assert_eq!(stalled(&record(&jobs, &[], &[], &[]), 2), None);
    assert_eq!(
        stalled(&record(&jobs, &[], &[], &[]), 1).map(|stall| stall.runs),
        Some(1)
    );
}

#[test]
fn a_planning_round_that_began_after_the_last_run_ended_has_seen_the_stuck_task() {
    let jobs = [run(1, 2, Yield::Nothing), run(2, 8, Yield::Nothing)];
    let seen = |rounds: &[Job]| stalled(&record(&jobs, &[], &[], rounds), 2).map(|stall| stall.seen);
    assert_eq!(seen(&[round(3, Yield::Unplanned)]), Some(true));
    assert_eq!(seen(&[round(3, Yield::Planned)]), Some(true));
    assert_eq!(
        seen(&[round(2, Yield::Unplanned)]),
        Some(false),
        "it began before the run ended"
    );
    assert_eq!(seen(&[round(3, Yield::Silent)]), Some(false));
    assert_eq!(seen(&[]), Some(false));
}

#[test]
fn a_change_of_the_task_lets_the_runs_before_it_go() {
    let jobs = [run(1, 2, Yield::Nothing), run(2, 8, Yield::Nothing)];
    let stuck = |history: &[Change], links: &[Link]| stalled(&record(&jobs, history, links, &[]), 2).is_some();
    assert!(stuck(&[], &[]));
    assert!(!stuck(&[change(11, Operation::Edit, "title")], &[]));
    assert!(!stuck(&[change(11, Operation::Edit, "area, criterion")], &[]));
    assert!(!stuck(&[change(11, Operation::Edit, "body")], &[]));
    assert!(!stuck(&[change(11, Operation::Status, "open → later")], &[]));
    assert!(!stuck(&[], &[link("t-3", Relation::PartOf, "t-1", 11)]));
    assert!(!stuck(&[], &[link("g-2", Relation::Blocks, "t-1", 11)]));
}

#[test]
fn what_does_not_reshape_the_task_leaves_it_stuck() {
    let jobs = [run(1, 2, Yield::Nothing), run(2, 8, Yield::Nothing)];
    let stuck = |history: &[Change], links: &[Link]| stalled(&record(&jobs, history, links, &[]), 2).is_some();
    assert!(stuck(&[change(11, Operation::Edit, "priority, tags, area")], &[]));
    assert!(stuck(&[change(11, Operation::Edit, "review cleared")], &[]));
    assert!(stuck(&[change(11, Operation::Checkpoint, "")], &[]));
    assert!(stuck(&[change(11, Operation::Release, "")], &[]));
    assert!(
        stuck(&[], &[link("t-1", Relation::Blocks, "t-9", 11)]),
        "a task it blocks is no new blocker"
    );
    assert!(stuck(&[], &[link("f-1", Relation::DerivedFrom, "t-1", 11)]));
    assert!(stuck(&[], &[link("t-3", Relation::PartOf, "g-1", 11)]));
}

#[test]
fn only_the_runs_that_began_after_the_last_change_count_toward_the_attempts() {
    let jobs = [
        run(1, 2, Yield::Nothing),
        run(2, 8, Yield::Nothing),
        run(3, 14, Yield::Returned),
    ];
    let history = [change(11, Operation::Edit, "criterion")];
    assert_eq!(stalled(&record(&jobs, &history, &[], &[]), 2), None);
    assert_eq!(
        stalled(&record(&jobs, &history, &[], &[]), 1).map(|stall| stall.runs),
        Some(1)
    );
    let later = [
        change(11, Operation::Edit, "criterion"),
        change(15, Operation::Status, "open"),
    ];
    assert_eq!(stalled(&record(&jobs, &later, &[], &[]), 1), None);
    let handed = [change(14, Operation::Edit, "title")];
    assert_eq!(
        stalled(&record(&jobs, &handed, &[], &[]), 1).map(|stall| stall.runs),
        Some(1),
        "a run that began at the change is counted"
    );
}

#[test]
fn a_blocker_a_run_added_itself_does_not_count_that_run_against_the_task() {
    let jobs = [run(1, 2, Yield::Nothing), run(2, 8, Yield::Returned)];
    let own = [link("g-2", Relation::Blocks, "t-1", 9)];
    assert_eq!(stalled(&record(&jobs, &[], &own, &[]), 1), None);
}

#[test]
fn the_latest_shaping_change_wins_and_the_fields_that_shape_are_the_text_of_the_task() {
    let history = [
        change(5, Operation::Status, "open → later"),
        change(9, Operation::Edit, "title"),
        change(7, Operation::Edit, "area"),
        change(20, Operation::Checkpoint, ""),
    ];
    let links = [
        link("t-3", Relation::PartOf, "t-1", 12),
        link("t-4", Relation::PartOf, "t-9", 30),
    ];
    assert_eq!(reshaped("t-1", &history, &links), 12);
    assert_eq!(reshaped("t-1", &history, &[]), 9);
    assert_eq!(reshaped("t-1", &[], &[]), 0);
    assert_eq!(SHAPING_FIELDS, ["title", "body", "criterion"]);
}
