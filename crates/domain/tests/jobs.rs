use hypha_domain::jobs::{
    FRUITLESS, MOST_ATTEMPTS, MOST_ENDING_CHARS, YIELDS, Yield, asks, ending, fruitless, in_run, judges, of_plan,
    of_review, of_task, told, unfinished,
};
use hypha_domain::kinds::Kind;
use hypha_domain::render::jobs::{MOST_LEFT_CHARS, stuck, stuck_title, waits};
use hypha_domain::statuses::Status;
use hypha_domain::values::{Checkpoint, Job, Node, OPERATIONS, Operation};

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

fn note(seq: i64, agent: &str, remaining: &str, uncertain: &str) -> Checkpoint {
    Checkpoint {
        task: "t-0001".to_owned(),
        seq,
        at: 100,
        agent: agent.to_owned(),
        done: String::new(),
        remaining: remaining.to_owned(),
        decisions: String::new(),
        uncertain: uncertain.to_owned(),
        late: false,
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
            "unreviewed",
            "silent"
        ]
    );
    assert!(!FRUITLESS.contains(&Yield::Silent));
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
fn a_task_asks_the_human_after_every_second_run_that_left_it_open_handed_back_or_not() {
    let jobs = [
        job("t-0001", Yield::Nothing),
        job("t-0002", Yield::Nothing),
        job("t-0001", Yield::Returned),
        job("t-0001", Yield::Nothing),
        job("t-0002", Yield::Concluded),
        job("t-0003", Yield::Dropped),
    ];
    assert_eq!(FRUITLESS, [Yield::Nothing, Yield::Returned]);
    assert_eq!(fruitless(&jobs, "t-0001"), 3);
    assert_eq!(fruitless(&jobs, "t-0002"), 1);
    assert_eq!(fruitless(&jobs, "t-0003"), 0);
    assert_eq!(MOST_ATTEMPTS, 2);
    let asked: Vec<bool> = (0..=4).map(asks).collect();
    assert_eq!(asked, [false, false, true, false, true]);
}

#[test]
fn a_task_whose_last_run_left_it_unfinished_waits_for_parts_that_came_after_that_run() {
    let made = |created_at: i64| Node {
        created_at,
        ..Node::new("t-0009", Kind::Task, "A part")
    };
    let running = Job {
        n: 3,
        ended_at: 0,
        result: String::new(),
        ..job("t-0001", Yield::Nothing)
    };
    let failed = [
        Job {
            n: 1,
            ..job("t-0001", Yield::Concluded)
        },
        Job {
            n: 2,
            ..job("t-0001", Yield::Nothing)
        },
        running,
    ];
    assert!(unfinished("t-0001", &failed, &[], &[]));
    assert!(unfinished("t-0001", &failed, &[made(159)], &[]));
    assert!(!unfinished("t-0001", &failed, &[made(159), made(160)], &[]));
    let returned = [Job {
        n: 1,
        ..job("t-0001", Yield::Returned)
    }];
    assert!(unfinished("t-0001", &returned, &[], &[]));
    let finished = [
        Job {
            n: 1,
            ..job("t-0001", Yield::Nothing)
        },
        Job {
            n: 2,
            ..job("t-0001", Yield::Concluded)
        },
    ];
    assert!(!unfinished("t-0001", &finished, &[], &[]));
    assert!(!unfinished("t-0002", &failed, &[], &[]));
}

#[test]
fn a_task_left_unfinished_waits_only_until_a_planning_or_rethinking_round_that_saw_it_has_ended() {
    let returned = [Job {
        n: 1,
        ..job("t-0001", Yield::Returned)
    }];
    let round = |started_at: i64, ended_at: i64, result: Yield| Job {
        n: 2,
        profile: "plan".to_owned(),
        node: String::new(),
        started_at,
        ended_at,
        ..job("", result)
    };
    assert!(!unfinished(
        "t-0001",
        &returned,
        &[],
        &[round(160, 190, Yield::Unplanned)]
    ));
    assert!(!unfinished(
        "t-0001",
        &returned,
        &[],
        &[round(170, 190, Yield::Planned)]
    ));
    assert!(unfinished("t-0001", &returned, &[], &[round(150, 190, Yield::Planned)]));
    assert!(unfinished("t-0001", &returned, &[], &[round(170, 0, Yield::Planned)]));
    assert!(unfinished("t-0001", &returned, &[], &[round(170, 190, Yield::Silent)]));
    let rethought = Job {
        profile: "rethink".to_owned(),
        ..round(170, 190, Yield::Planned)
    };
    assert!(!unfinished("t-0001", &returned, &[], &[rethought]));
    let earlier = Job {
        n: 0,
        ..round(160, 160, Yield::Unplanned)
    };
    assert!(unfinished("t-0001", &returned, &[], &[earlier]));
}

#[test]
fn a_task_stays_with_its_work_run_until_the_run_has_ended_or_lapsed() {
    let open = Job {
        n: 2,
        ended_at: 0,
        result: String::new(),
        ..job("t-0001", Yield::Nothing)
    };
    let live = ["a".to_owned()];
    assert!(in_run("t-0001", std::slice::from_ref(&open), &live));
    assert!(!in_run("t-0001", std::slice::from_ref(&open), &[]));
    assert!(!in_run("t-0002", std::slice::from_ref(&open), &live));
    assert!(!in_run("t-0001", &[job("t-0001", Yield::Returned)], &live));
    let reviewing = Job {
        profile: "review".to_owned(),
        ..open.clone()
    };
    assert!(!in_run("t-0001", &[reviewing], &live));
    let elsewhere = Job {
        name: "b".to_owned(),
        ..open
    };
    assert!(!in_run("t-0001", &[elsewhere], &live));
}

#[test]
fn a_stuck_task_asks_what_should_change_with_what_its_last_runs_left_and_says_that_it_waits() {
    assert_eq!(
        stuck_title("t-0001", 2),
        "t-0001 has no result after 2 runs: what should change?"
    );
    let late = Checkpoint {
        late: true,
        ..note(9, "z", "", "came after the claim was lost")
    };
    let notes = [
        note(7, "c", "the header row", ""),
        late,
        note(3, "a", "", "an older run"),
        note(5, "b", "the header row", "no permission to run the check\n"),
    ];
    let last: Vec<(i64, &str)> = told(&notes)
        .iter()
        .map(|left| (left.seq, left.agent.as_str()))
        .collect();
    assert_eq!(last, [(5, "b"), (7, "c")]);
    assert_eq!(
        stuck(&told(&notes)),
        "No run finished this task. What the last runs left:\n- b: no permission to run the check\n- c: the header \
         row\nAnswer with what should change, split the task into parts, or drop it: the task waits until this \
         question is settled."
    );
    let wordy = note(1, "a", "", &"x".repeat(900));
    let silent = note(2, "b", " ", "");
    let said = stuck(&told(&[wordy, silent]));
    assert!(
        said.contains(&format!("\n- a: {}…\n- b: nothing\n", "x".repeat(MOST_LEFT_CHARS))),
        "{said}"
    );
    assert_eq!(told(&[]), Vec::<&Checkpoint>::new());
    assert_eq!(
        waits("t-0001", "q-0001"),
        "t-0001 now waits on q-0001, which asks you what should change\n"
    );
}
