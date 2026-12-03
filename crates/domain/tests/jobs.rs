use hypha_domain::jobs::{
    MOST_ATTEMPTS, MOST_ENDING_CHARS, YIELDS, Yield, asks, ending, fruitless, judges, of_plan, of_review, of_task,
};
use hypha_domain::kinds::Kind;
use hypha_domain::render::jobs::{STUCK, stuck_title, waits};
use hypha_domain::statuses::Status;
use hypha_domain::values::{Job, Node, OPERATIONS, Operation};

fn job(node: &str, result: Yield) -> Job {
    Job {
        n: 0,
        name: "a".to_owned(),
        profile: "work".to_owned(),
        node: node.to_owned(),
        started_at: 100,
        ended_at: 160,
        ending: "a ended with exit code 1".to_owned(),
        result: result.name().to_owned(),
    }
}

#[test]
fn every_yield_has_a_name_of_its_own() {
    let names: Vec<&str> = YIELDS.iter().map(|yielded| yielded.name()).collect();
    assert_eq!(
        names,
        [
            "concluded",
            "dropped",
            "returned",
            "nothing",
            "planned",
            "unplanned",
            "reviewed",
            "unreviewed"
        ]
    );
}

#[test]
fn a_run_yields_what_its_task_shows_once_the_command_ended() {
    let task = Node::new("t-0001", Kind::Task, "Parse tables");
    let done = Node {
        status: Status::Done,
        ..task.clone()
    };
    let dropped = Node {
        status: Status::Dropped,
        ..task.clone()
    };
    assert_eq!(of_task(&done, false), Yield::Concluded);
    assert_eq!(of_task(&dropped, false), Yield::Dropped);
    assert_eq!(of_task(&task, false), Yield::Returned);
    assert_eq!(of_task(&task, true), Yield::Nothing);
    assert_eq!(of_task(&done, true), Yield::Nothing);
    assert_eq!(of_plan(0), Yield::Unplanned);
    assert_eq!(of_plan(2), Yield::Planned);
    assert_eq!(of_review(0), Yield::Unreviewed);
    assert_eq!(of_review(2), Yield::Reviewed);
}

#[test]
fn only_a_verdict_on_a_finding_is_a_judgement() {
    for operation in OPERATIONS {
        assert_eq!(
            judges(operation),
            matches!(operation, Operation::Verify | Operation::Retract),
            "{operation:?}"
        );
    }
}

#[test]
fn how_a_run_ended_is_kept_trimmed_and_short() {
    assert_eq!(ending("a ended with exit code 1\n"), "a ended with exit code 1");
    assert_eq!(ending(&"x".repeat(900)).chars().count(), MOST_ENDING_CHARS);
}

#[test]
fn a_task_asks_the_human_after_every_second_run_without_a_result() {
    let jobs = [
        job("t-0001", Yield::Nothing),
        job("t-0002", Yield::Nothing),
        job("t-0001", Yield::Returned),
        job("t-0001", Yield::Nothing),
    ];
    assert_eq!(fruitless(&jobs, "t-0001"), 2);
    assert_eq!(fruitless(&jobs, "t-0002"), 1);
    assert_eq!(fruitless(&jobs, "t-0003"), 0);
    assert_eq!(MOST_ATTEMPTS, 2);
    let asked: Vec<bool> = (0..=4).map(asks).collect();
    assert_eq!(asked, [false, false, true, false, true]);
}

#[test]
fn a_stuck_task_asks_what_should_change_and_says_that_it_waits() {
    assert_eq!(
        stuck_title("t-0001", 2),
        "t-0001 has no result after 2 runs: what should change?"
    );
    assert!(STUCK.starts_with("Each run ended before it concluded"), "{STUCK}");
    assert_eq!(
        waits("t-0001", "q-0001"),
        "t-0001 now waits on q-0001, which asks you what should change\n"
    );
}
