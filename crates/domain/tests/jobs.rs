use hypha_domain::jobs::{
    FRUITLESS, MOST_ENDING_CHARS, YIELDS, Yield, asks, awaits_review, ending, fruitless, judges, of_decision, of_plan,
    of_review, of_task, of_tidy, reviews, run_of, told, unfinished,
};
use hypha_domain::kinds::Kind;
use hypha_domain::render::jobs::{MOST_LEFT_CHARS, stuck, stuck_title, waits};
use hypha_domain::statuses::Status;
use hypha_domain::values::{Checkpoint, Job, Node, OPERATIONS, Operation};

fn job(node: &str, result: Yield) -> Job {
    Job {
        ended_at: 160,
        ending: "a ended with exit code 1".to_owned(),
        result: result.name().to_owned(),
        ended_seq: 20,
        ended_n: 3,
        ..Job::new("a", "work", node, 100)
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
            "silent",
            "tidied",
            "untidied",
            "decided",
            "left",
            "lost"
        ]
    );
    assert!(!FRUITLESS.contains(&Yield::Silent));
    assert!(!FRUITLESS.contains(&Yield::Lost), "a lost run is no try of its task");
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
    assert_eq!(of_tidy(0), Yield::Untidied);
    assert_eq!(of_tidy(2), Yield::Tidied);
    assert_eq!(of_decision(false), Yield::Left);
    assert_eq!(of_decision(true), Yield::Decided);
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
        job("t-0001", Yield::Lost),
        job("t-0003", Yield::Dropped),
    ];
    assert_eq!(FRUITLESS, [Yield::Nothing, Yield::Returned]);
    assert_eq!(fruitless(&jobs, "t-0001"), 3);
    assert_eq!(fruitless(&jobs, "t-0002"), 1);
    assert_eq!(fruitless(&jobs, "t-0003"), 0);
    assert!(!asks(0, 1) && asks(1, 1) && asks(2, 1));
    assert!(!asks(2, 3) && asks(3, 3) && asks(6, 3));
    let asked: Vec<bool> = (0..=4).map(|runs| asks(runs, 2)).collect();
    assert_eq!(asked, [false, false, true, false, true]);
}

#[test]
fn a_task_whose_last_run_left_it_unfinished_waits_for_parts_that_came_after_that_run_whatever_the_second() {
    let made = |created_seq: i64| Node {
        created_at: 160,
        created_seq,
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
    assert!(unfinished("t-0001", &failed, &[made(20)], &[]));
    assert!(!unfinished("t-0001", &failed, &[made(20), made(21)], &[]));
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
fn a_task_left_unfinished_waits_only_until_a_round_begun_after_its_run_ended_has_ended_whatever_the_second() {
    let returned = [Job {
        n: 1,
        ..job("t-0001", Yield::Returned)
    }];
    let round = |n: i64, ended_at: i64, result: Yield| Job {
        n,
        profile: "plan".to_owned(),
        node: String::new(),
        started_at: 160,
        ended_at,
        ended_n: n,
        ..job("", result)
    };
    assert!(!unfinished(
        "t-0001",
        &returned,
        &[],
        &[round(4, 160, Yield::Unplanned)]
    ));
    assert!(!unfinished("t-0001", &returned, &[], &[round(4, 160, Yield::Planned)]));
    assert!(unfinished("t-0001", &returned, &[], &[round(3, 160, Yield::Planned)]));
    assert!(unfinished("t-0001", &returned, &[], &[round(4, 0, Yield::Planned)]));
    assert!(unfinished("t-0001", &returned, &[], &[round(4, 160, Yield::Silent)]));
    let rethought = Job {
        profile: "rethink".to_owned(),
        ..round(4, 160, Yield::Planned)
    };
    assert!(!unfinished("t-0001", &returned, &[], &[rethought]));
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
    assert_eq!(run_of("t-0001", std::slice::from_ref(&open), &live), Some("a"));
    assert_eq!(run_of("t-0001", std::slice::from_ref(&open), &[]), None);
    assert_eq!(run_of("t-0002", std::slice::from_ref(&open), &live), None);
    assert_eq!(run_of("t-0001", &[job("t-0001", Yield::Returned)], &live), None);
    let reviewing = Job {
        profile: "review".to_owned(),
        ..open.clone()
    };
    assert_eq!(run_of("t-0001", &[reviewing], &live), None);
    let elsewhere = Job {
        name: "b".to_owned(),
        ..open
    };
    assert_eq!(run_of("t-0001", &[elsewhere], &live), None);
}

#[test]
fn a_finding_awaits_review_until_two_review_runs_that_were_given_it_have_ended_and_while_none_runs() {
    let finding = Node {
        created_seq: 10,
        ..Node::new("f-0001", Kind::Finding, "Tables need lines")
    };
    let review = |started_seq: i64, ended_at: i64| Job {
        profile: "review".to_owned(),
        ended_at,
        started_seq,
        ..job("t-0001", Yield::Unreviewed)
    };
    let live = ["a".to_owned()];
    assert!(awaits_review(&finding, &[], &live, 2));
    assert!(awaits_review(&finding, &[review(10, 160)], &live, 2));
    assert!(!awaits_review(&finding, &[review(10, 160), review(12, 170)], &live, 2));
    assert!(
        awaits_review(&finding, &[review(9, 160), review(12, 170)], &live, 2),
        "a run begun before it never saw it"
    );
    assert!(
        !awaits_review(&finding, &[review(12, 0)], &live, 2),
        "one reviewer at a time"
    );
    assert!(awaits_review(&finding, &[review(12, 0)], &[], 2));
    assert!(
        awaits_review(&finding, &[review(12, 0), review(10, 160)], &[], 2),
        "a run that never ended is no review"
    );
    let lost = Job {
        result: Yield::Lost.name().to_owned(),
        ..review(12, 170)
    };
    assert!(
        awaits_review(&finding, &[review(10, 160), lost.clone(), lost.clone()], &[], 2),
        "a lost review leaves the finding in the queue"
    );
    assert_eq!(reviews(&finding, &[lost]), 0);
    let worked = Job {
        started_seq: 12,
        ..job("t-0001", Yield::Concluded)
    };
    assert!(awaits_review(&finding, &[worked.clone(), worked], &live, 2));
    assert!(awaits_review(&finding, &[review(10, 160), review(12, 170)], &live, 3));
    assert!(!awaits_review(&finding, &[], &live, 0), "the policy asks for no review");
    assert_eq!(reviews(&finding, &[review(9, 160), review(10, 160), review(12, 0)]), 1);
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
    let last: Vec<(i64, &str)> = told(&notes, 2)
        .iter()
        .map(|left| (left.seq, left.agent.as_str()))
        .collect();
    assert_eq!(last, [(5, "b"), (7, "c")]);
    assert_eq!(told(&notes, 3).len(), 3);
    assert_eq!(told(&notes, 1).iter().map(|left| left.seq).collect::<Vec<i64>>(), [7]);
    assert_eq!(
        stuck(&told(&notes, 2)),
        "No run finished this task. What the last runs left:\n- b: no permission to run the check\n- c: the header \
         row\nAnswer with what should change, split the task into parts, or drop it: the task waits until this \
         question is settled."
    );
    let wordy = note(1, "a", "", &"x".repeat(900));
    let silent = note(2, "b", " ", "");
    let said = stuck(&told(&[wordy, silent], 2));
    assert!(
        said.contains(&format!("\n- a: {}…\n- b: nothing\n", "x".repeat(MOST_LEFT_CHARS))),
        "{said}"
    );
    assert_eq!(told(&[], 2), Vec::<&Checkpoint>::new());
    assert_eq!(
        waits("t-0001", "q-0001"),
        "t-0001 now waits on q-0001, which asks you what should change\n"
    );
}
