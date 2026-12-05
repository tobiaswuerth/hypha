use hypha_domain::ago::{HOUR, MINUTE};
use hypha_domain::kinds::{KINDS, Kind};
use hypha_domain::ranking::GRACE_SECONDS;
use hypha_domain::states::{Facts, TaskState, state};
use hypha_domain::statuses::Status;
use hypha_domain::values::{Claim, HUMAN, Node};

const NOW: i64 = 100 * HOUR;

fn task(id: &str) -> Node {
    Node::new(id, Kind::Task, "a task")
}

fn at(status: Status) -> Node {
    Node { status, ..task("t-1") }
}

fn claimed(owner: &str, lease_until: i64) -> Node {
    Node {
        status: Status::Claimed,
        claim: Some(Claim {
            owner: owner.to_owned(),
            session: 0,
            lease_until,
            taken_at: NOW - HOUR,
        }),
        ..task("t-1")
    }
}

fn blocker(id: &str, kind: Kind, status: Status) -> Node {
    Node {
        status,
        ..Node::new(id, kind, "a blocker")
    }
}

fn asked(id: &str, recipient: &str) -> Node {
    Node {
        recipient: recipient.to_owned(),
        ..blocker(id, Kind::Question, Status::Open)
    }
}

fn of(node: &Node, facts: &Facts<'_>) -> TaskState {
    state(node, facts, NOW)
}

#[test]
fn an_open_task_that_nothing_holds_is_ready() {
    assert_eq!(of(&at(Status::Open), &Facts::default()), TaskState::Ready);
}

#[test]
fn a_live_claim_runs_the_task_and_a_lapsed_one_leaves_it_ready() {
    let facts = Facts::default();
    assert_eq!(
        of(&claimed("b", NOW + MINUTE), &facts),
        TaskState::Running("b".to_owned())
    );
    assert_eq!(
        of(&claimed("b", NOW - GRACE_SECONDS + 1), &facts),
        TaskState::Running("b".to_owned())
    );
    assert_eq!(of(&claimed("b", NOW - GRACE_SECONDS), &facts), TaskState::Ready);
    assert_eq!(of(&at(Status::Claimed), &facts), TaskState::Ready);
}

#[test]
fn a_task_a_work_run_holds_runs_under_the_name_of_the_run() {
    let facts = Facts {
        run: Some("a3"),
        ..Facts::default()
    };
    assert_eq!(of(&at(Status::Open), &facts), TaskState::Running("a3".to_owned()));
    assert_eq!(
        of(&claimed("b", NOW + MINUTE), &facts),
        TaskState::Running("b".to_owned())
    );
    assert_eq!(
        of(&claimed("b", NOW - HOUR), &facts),
        TaskState::Running("a3".to_owned())
    );
}

#[test]
fn a_task_waits_on_every_blocker_and_part_that_is_not_settled() {
    let blockers = [
        blocker("g-1", Kind::Goal, Status::Open),
        blocker("t-2", Kind::Task, Status::Done),
        blocker("t-3", Kind::Task, Status::Later),
        blocker("hy-4", Kind::Hypothesis, Status::Dropped),
        blocker("t-5", Kind::Task, Status::Claimed),
        asked("q-6", "agent"),
    ];
    let facts = Facts {
        blockers: &blockers,
        ..Facts::default()
    };
    let waits = TaskState::Waits(["g-1", "t-3", "t-5", "q-6"].map(str::to_owned).to_vec());
    assert_eq!(of(&at(Status::Open), &facts), waits);
}

#[test]
fn a_task_is_ready_only_when_every_blocker_is_settled() {
    for kind in KINDS.into_iter().filter(|kind| kind.blocker()) {
        for &status in kind.statuses() {
            let blockers = [blocker("x-1", kind, status)];
            let facts = Facts {
                blockers: &blockers,
                ..Facts::default()
            };
            let expected = if status.settled() {
                TaskState::Ready
            } else {
                TaskState::Waits(vec!["x-1".to_owned()])
            };
            assert_eq!(of(&at(Status::Open), &facts), expected, "{kind} {status}");
        }
    }
}

#[test]
fn a_task_stuck_on_an_open_question_to_the_human_names_the_question() {
    let blockers = [
        blocker("t-2", Kind::Task, Status::Open),
        asked("q-3", "agent"),
        asked("q-4", HUMAN),
        asked("q-5", HUMAN),
    ];
    let reaching = ["q-4".to_owned(), "q-5".to_owned()];
    let facts = Facts {
        blockers: &blockers,
        reaching: &reaching,
        ..Facts::default()
    };
    assert_eq!(of(&at(Status::Open), &facts), TaskState::Stuck("q-4".to_owned()));
    let unreached = Facts {
        blockers: &blockers,
        ..Facts::default()
    };
    assert_eq!(
        of(&at(Status::Open), &unreached),
        TaskState::Waits(["t-2", "q-3", "q-4", "q-5"].map(str::to_owned).to_vec())
    );
    let answered = [Node {
        status: Status::Answered,
        ..asked("q-4", HUMAN)
    }];
    let facts = Facts {
        blockers: &answered,
        reaching: &reaching,
        ..Facts::default()
    };
    assert_eq!(of(&at(Status::Open), &facts), TaskState::Ready);
}

#[test]
fn a_task_in_a_cycle_of_waiting_is_deadlocked_with_the_others_and_not_merely_waiting() {
    let blockers = [blocker("t-2", Kind::Task, Status::Open), asked("q-3", HUMAN)];
    let circle = ["t-2".to_owned(), "t-4".to_owned()];
    let reaching = ["q-3".to_owned()];
    let facts = Facts {
        blockers: &blockers,
        reaching: &reaching,
        circle: &circle,
        ..Facts::default()
    };
    let state = of(&at(Status::Open), &facts);
    assert_eq!(state, TaskState::Deadlocked(circle.to_vec()));
    assert_eq!(state.name(), "deadlocked");
    let running = Facts {
        run: Some("a3"),
        ..facts
    };
    assert_eq!(of(&at(Status::Open), &running), TaskState::Running("a3".to_owned()));
    let parked = Facts { parked: true, ..facts };
    assert_eq!(of(&at(Status::Open), &parked), TaskState::Later);
}

#[test]
fn a_task_a_run_left_unfinished_waits_for_planning() {
    let facts = Facts {
        unfinished: true,
        ..Facts::default()
    };
    assert_eq!(of(&at(Status::Open), &facts), TaskState::Planning);
}

#[test]
fn a_task_of_a_goal_that_ended_is_moot_and_one_of_a_later_goal_is_later() {
    let moot = Facts {
        moot: true,
        ..Facts::default()
    };
    let parked = Facts {
        parked: true,
        ..Facts::default()
    };
    assert_eq!(of(&at(Status::Open), &moot), TaskState::Moot);
    assert_eq!(of(&at(Status::Open), &parked), TaskState::Later);
    assert_eq!(of(&at(Status::Later), &Facts::default()), TaskState::Later);
}

#[test]
fn a_done_task_is_in_review_while_findings_of_it_are_not_verified() {
    let reviewing = Facts {
        findings: 2,
        ..Facts::default()
    };
    assert_eq!(of(&at(Status::Done), &reviewing), TaskState::Review(2));
    assert_eq!(of(&at(Status::Done), &Facts::default()), TaskState::Done);
    assert_eq!(of(&at(Status::Dropped), &reviewing), TaskState::Dropped);
}

#[test]
fn one_state_wins_by_this_precedence_running_later_moot_deadlocked_stuck_waits_planning_ready() {
    let blockers = [asked("q-1", HUMAN), blocker("t-2", Kind::Task, Status::Open)];
    let reaching = ["q-1".to_owned()];
    let circle = ["t-2".to_owned()];
    let mut facts = Facts {
        blockers: &blockers,
        reaching: &reaching,
        circle: &circle,
        run: Some("a1"),
        moot: true,
        parked: true,
        unfinished: true,
        findings: 3,
    };
    let held = claimed("b", NOW + MINUTE);
    assert_eq!(of(&held, &facts), TaskState::Running("b".to_owned()));
    assert_eq!(of(&at(Status::Open), &facts), TaskState::Running("a1".to_owned()));
    facts.run = None;
    assert_eq!(of(&at(Status::Open), &facts), TaskState::Later);
    facts.parked = false;
    assert_eq!(of(&at(Status::Open), &facts), TaskState::Moot);
    facts.moot = false;
    assert_eq!(of(&at(Status::Open), &facts), TaskState::Deadlocked(circle.to_vec()));
    facts.circle = &[];
    assert_eq!(of(&at(Status::Open), &facts), TaskState::Stuck("q-1".to_owned()));
    let waiting = [blocker("t-2", Kind::Task, Status::Open)];
    facts.blockers = &waiting;
    assert_eq!(of(&at(Status::Open), &facts), TaskState::Waits(vec!["t-2".to_owned()]));
    facts.blockers = &[];
    assert_eq!(of(&at(Status::Open), &facts), TaskState::Planning);
    facts.unfinished = false;
    assert_eq!(of(&at(Status::Open), &facts), TaskState::Ready);
    assert_eq!(of(&at(Status::Done), &facts), TaskState::Review(3));
}

#[test]
fn every_state_has_a_name_of_its_own_that_the_view_reads() {
    let all = [
        TaskState::Ready,
        TaskState::Running("b".to_owned()),
        TaskState::Waits(vec!["t-2".to_owned()]),
        TaskState::Planning,
        TaskState::Stuck("q-1".to_owned()),
        TaskState::Moot,
        TaskState::Later,
        TaskState::Review(1),
        TaskState::Done,
        TaskState::Dropped,
    ];
    let names: Vec<&str> = all.iter().map(TaskState::name).collect();
    assert_eq!(
        names,
        [
            "ready", "running", "waits", "planning", "stuck", "moot", "later", "review", "done", "dropped"
        ]
    );
}
