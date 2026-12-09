use hypha_domain::ago::MINUTE;
use hypha_domain::kinds::Kind;
use hypha_domain::planning::{PLAN, Turn};
use hypha_domain::proofs::Proof;
use hypha_domain::render::agenda::{
    Agenda, Blocked, Later, Left, MOST_PLANNED, NEW_GOAL, Waiting, agenda, holder, how, resting, waits,
};
use hypha_domain::render::orient::Progress;
use hypha_domain::statuses::Status;
use hypha_domain::values::{Checkpoint, Claim, Lease, Node};

const NOW: i64 = 100_000;

fn lease(owner: &str) -> Lease {
    Lease {
        name: PLAN.to_owned(),
        owner: owner.to_owned(),
        until: NOW + 10 * MINUTE,
        seq: 4,
    }
}

fn task(id: &str, status: Status) -> Node {
    Node {
        status,
        ..Node::new(id, Kind::Task, "Parse")
    }
}

fn claimed(id: &str, owner: &str) -> Node {
    Node {
        claim: Some(Claim {
            owner: owner.to_owned(),
            session: 0,
            lease_until: NOW + 12 * MINUTE,
            taken_at: NOW,
        }),
        ..task(id, Status::Claimed)
    }
}

fn progress(id: &str, criterion: &str, tasks: Vec<Node>) -> Progress {
    Progress {
        goal: Node {
            criterion: criterion.to_owned(),
            ..Node::new(id, Kind::Goal, "Tables load")
        },
        tasks,
    }
}

fn empty(turn: Turn, claim: bool) -> Agenda {
    Agenda {
        goals: vec![progress("g-1", "all load", vec![task("t-1", Status::Open)])],
        closed: 0,
        waiting: Vec::new(),
        turn,
        claim,
        questions: Vec::new(),
        hypotheses: Vec::new(),
        blocked: Vec::new(),
        claims: Vec::new(),
        deadlocks: Vec::new(),
        unfinished: Vec::new(),
        stuck: Vec::new(),
        unmet: Vec::new(),
        answered: Vec::new(),
        later: Vec::new(),
        proofs: Vec::new(),
        ready: 0,
        minutes: 5,
        tasks: 3,
        human: true,
        now: NOW,
    }
}

#[test]
fn a_planner_sees_under_each_goal_what_its_check_said_last() {
    let failing = Proof {
        seq: 9,
        at: NOW - 3 * MINUTE,
        said: "exit 1: budget warns on add FAILED".to_owned(),
        ..Proof::new("g-1", "python -m unittest")
    };
    let view = Agenda {
        proofs: vec![failing, Proof::new("g-9", "true")],
        ..empty(Turn::Plan(lease("a")), true)
    };
    let text = agenda(&view);
    assert!(
        text.contains("\n           check `python -m unittest` failed 3 min ago: exit 1: budget warns on add FAILED\n"),
        "{text}"
    );
    assert!(!text.contains("`true`"), "{text}");
}

#[test]
fn a_settled_goal_with_a_check_waits_for_its_check_instead_of_being_marked_by_hand() {
    let failing = Proof {
        seq: 9,
        at: NOW - 3 * MINUTE,
        said: "exit 1: 2 failed".to_owned(),
        ..Proof::new("g-1", "cargo test")
    };
    let view = Agenda {
        goals: vec![progress("g-1", "all load", vec![task("t-1", Status::Done)])],
        proofs: vec![failing],
        ..empty(Turn::Busy(lease("a")), false)
    };
    let text = agenda(&view);
    assert!(
        text.contains(
            "g-1 \"Tables load\" has all its tasks settled: Hypha marks it met once its check passes; check `cargo \
             test` failed 3 min ago: exit 1: 2 failed\n"
        ),
        "{text}"
    );
    assert!(!text.contains("--status met"), "{text}");
}

#[test]
fn without_an_open_goal_the_answer_says_how_to_add_one() {
    let none = Agenda {
        goals: Vec::new(),
        ..empty(Turn::Plan(lease("a")), true)
    };
    assert_eq!(agenda(&none), format!("nothing ready, and no goal yet: {NEW_GOAL}\n"));
    let met = Agenda { closed: 2, ..none };
    assert_eq!(
        agenda(&met),
        format!("nothing ready: every goal is met or dropped; {NEW_GOAL} sets the next\n")
    );
}

#[test]
fn the_planner_gets_goals_questions_hypotheses_blocked_tasks_claims_and_how_to_add_tasks() {
    let view = Agenda {
        goals: vec![
            progress("g-1", "all load", vec![task("t-1", Status::Done)]),
            progress("g-2", "", Vec::new()),
        ],
        waiting: vec![Waiting {
            task: claimed("t-4", "b"),
            waiting: vec![task("t-5", Status::Open), task("t-6", Status::Open)],
        }],
        questions: vec![Node {
            author: "b".to_owned(),
            recipient: "human".to_owned(),
            ..Node::new("q-1", Kind::Question, "Which parser?")
        }],
        hypotheses: (0..=MOST_PLANNED)
            .map(|place| Node::new(&format!("hy-{place}"), Kind::Hypothesis, "Lines mark spans"))
            .collect(),
        blocked: vec![Blocked {
            task: task("t-5", Status::Open),
            blockers: vec![claimed("t-4", "b"), Node::new("q-1", Kind::Question, "Which parser?")],
        }],
        claims: vec![claimed("t-4", "b")],
        ..empty(Turn::Plan(lease("a")), true)
    };
    let text = agenda(&view);
    let expected = [
        "nothing ready: you plan what comes next, the planning lease is yours (10 min left)\n",
        "g-1 \"Tables load\" has all its tasks settled: check its criterion, then hypha update g-1 --status met\n",
        "b on t-4 \"Parse\" · 12 min left: t-5, t-6 wait on it\n",
        "GOALS      g-1 \"Tables load\" · when: all load · 1 of 1 tasks settled\n",
        "           g-2 \"Tables load\" · no tasks yet\n",
        "QUESTIONS  q-1 \"Which parser?\" asked by b to human\n",
        "UNTESTED   hy-0 \"Lines mark spans\"\n",
        "           1 more: hypha find --kind hypothesis --status open\n",
        "BLOCKED    t-5 \"Parse\" waits on t-4, q-1\n",
        "CLAIMS     b on t-4 \"Parse\" · 12 min left\n",
        "ADD        hypha add task \"<title>\" --parent g-1 --from <the findings and tasks it follows from, or g-1> \
         --criterion \"<how to tell>\"\n",
    ];
    for part in expected {
        assert!(text.contains(part), "{part} in {text}");
    }
    assert!(text.ends_with(&format!("HOW        {}\n", how(5, 3))), "{text}");
    assert!(text.starts_with(expected.first().copied().unwrap_or_default()));
}

#[test]
fn a_planner_sizes_a_task_to_fill_a_run_and_keeps_work_that_builds_on_itself_together() {
    let told = how(5, 3);
    assert!(how(5, 7).contains("Add at most 7 now"));
    assert!(
        told.starts_with(
            "each task is as much as one worker carries through in 5 min: work that builds on what it \
                          finds stays in one task, so that one agent keeps what it learned, and a small goal takes one \
                          task."
        ),
        "{told}"
    );
    assert!(!told.contains("one step"), "{told}");
}

#[test]
fn a_goal_without_an_open_task_is_planned_first_while_tasks_are_ready() {
    let first = Agenda {
        goals: vec![progress("g-2", "all load", Vec::new())],
        ready: 3,
        ..empty(Turn::Plan(lease("a")), true)
    };
    let text = agenda(&first);
    assert!(
        text.starts_with(
            "a goal has no open task yet: you plan it first, the planning lease is yours (10 min left), and 3 ready \
             tasks wait\n"
        ),
        "{text}"
    );
}

#[test]
fn without_claim_busy_or_idle_the_answer_says_who_plans_and_lists_nothing_to_plan() {
    let offered = agenda(&empty(Turn::Plan(lease("a")), false));
    assert_eq!(
        offered,
        "nothing ready: hypha next --claim takes the planning lease and lists what to plan\n"
    );
    let busy = agenda(&empty(Turn::Busy(lease("c")), true));
    assert_eq!(
        busy,
        "nothing ready: c plans what comes next (10 min left); meanwhile hypha review\n"
    );
    let idle = agenda(&empty(Turn::Idle(lease("c")), true));
    assert_eq!(
        idle,
        "nothing ready, and nothing new since the last planning round by c: hypha review, or wait for new goals, \
         questions, findings or hints\n"
    );
}

#[test]
fn goals_to_check_and_claims_tasks_wait_on_are_cut_at_the_budget() {
    let view = Agenda {
        goals: (0..12)
            .map(|place| progress(&format!("g-{place:02}"), "", vec![task("t-1", Status::Done)]))
            .collect(),
        waiting: (0..=MOST_PLANNED)
            .map(|place| Waiting {
                task: claimed(&format!("t-{place}"), "b"),
                waiting: vec![task("t-9", Status::Open)],
            })
            .collect(),
        ..empty(Turn::Busy(lease("c")), true)
    };
    let text = agenda(&view);
    let expected = "nothing ready: c plans what comes next (10 min left); meanwhile hypha review\n\
         g-00 \"Tables load\" has all its tasks settled: check its criterion, then hypha update g-00 --status met\n\
         g-01 \"Tables load\" has all its tasks settled: check its criterion, then hypha update g-01 --status met\n\
         g-02 \"Tables load\" has all its tasks settled: check its criterion, then hypha update g-02 --status met\n\
         g-03 \"Tables load\" has all its tasks settled: check its criterion, then hypha update g-03 --status met\n\
         g-04 \"Tables load\" has all its tasks settled: check its criterion, then hypha update g-04 --status met\n\
         7 more: hypha find --kind goal --status open\n\
         b on t-0 \"Parse\" · 12 min left: t-9 waits on it\n\
         b on t-1 \"Parse\" · 12 min left: t-9 waits on it\n\
         b on t-2 \"Parse\" · 12 min left: t-9 waits on it\n\
         b on t-3 \"Parse\" · 12 min left: t-9 waits on it\n\
         b on t-4 \"Parse\" · 12 min left: t-9 waits on it\n\
         1 more: hypha find --status claimed\n";
    assert_eq!(text, expected);
}

#[test]
fn an_idle_planning_round_names_its_planner_and_what_starts_the_next() {
    assert_eq!(
        resting("a", true),
        "none, and nothing new since a's planning round: hypha hint \"<what to plan>\", or hypha add goal or \
         question, starts the next one"
    );
}

#[test]
fn a_planner_with_only_goals_gets_the_goals_and_how_to_add_a_task() {
    let expected = format!(
        "nothing ready: you plan what comes next, the planning lease is yours (10 min left)\n\
         GOALS      g-1 \"Tables load\" · when: all load · 0 of 1 tasks settled\n\
         ADD        hypha add task \"<title>\" --parent g-1 --from <the findings and tasks it follows from, or g-1> \
         --criterion \"<how to tell>\"\n\
         HOW        {}\n",
        how(5, 3)
    );
    assert_eq!(agenda(&empty(Turn::Plan(lease("a")), true)), expected);
}

#[test]
fn the_planner_reads_what_is_known_of_each_goal_and_what_unfinished_tasks_left() {
    let mut known = progress("g-1", "all load", Vec::new());
    known.goal.body = format!("The importer\nreads ten tables. {}", "x".repeat(700));
    let note = Checkpoint {
        task: "t-1".to_owned(),
        seq: 3,
        at: NOW,
        agent: "a".to_owned(),
        done: String::new(),
        remaining: "the header row".to_owned(),
        decisions: String::new(),
        uncertain: "the run ended before it concluded: a ran out of its 5 min".to_owned(),
        late: false,
    };
    let view = Agenda {
        goals: vec![known, progress("g-2", "all load", Vec::new())],
        unfinished: vec![
            Left {
                task: task("t-1", Status::Open),
                note: Some(note),
            },
            Left {
                task: task("t-2", Status::Open),
                note: None,
            },
        ],
        ..empty(Turn::Plan(lease("a")), true)
    };
    let text = agenda(&view);
    let body = format!("The importer reads ten tables. {}…", "x".repeat(569));
    let expected = format!(
        "GOALS      g-1 \"Tables load\" · when: all load · no tasks yet\n           known: {body}\n           g-2 \
         \"Tables load\" · when: all load · no tasks yet\nUNFINISHED  t-1 \"Parse\" · the header row · the run ended \
         before it concluded: a ran out of its 5 min\n            t-2 \"Parse\"\n"
    );
    assert!(text.contains(&expected), "{text}");
}

#[test]
fn the_planner_gets_the_later_tasks_and_goals_with_the_goals_they_serve_and_how_to_take_one_up() {
    let view = Agenda {
        later: (0..=MOST_PLANNED)
            .map(|place| Later {
                item: task(&format!("t-{place}"), Status::Later),
                serves: vec!["g-1".to_owned(), "g-2".to_owned()],
            })
            .chain([Later {
                item: Node {
                    status: Status::Later,
                    ..Node::new("g-9", Kind::Goal, "Tables export")
                },
                serves: Vec::new(),
            }])
            .collect(),
        ..empty(Turn::Plan(lease("a")), true)
    };
    let text = agenda(&view);
    let expected = "LATER      t-0 \"Parse\" · serves g-1, g-2 · hypha update t-0 --status open\n           t-1 \"Parse\" · serves \
                    g-1, g-2 · hypha update t-1 --status open\n";
    assert!(text.contains(expected), "{text}");
    assert!(
        text.contains("\n           2 more: hypha find --status later\n"),
        "{text}"
    );
    assert!(!text.contains("t-5 \"Parse\""), "{text}");
    let only = Agenda {
        later: vec![Later {
            item: Node {
                status: Status::Later,
                ..Node::new("g-9", Kind::Goal, "Tables export")
            },
            serves: Vec::new(),
        }],
        ..empty(Turn::Plan(lease("a")), true)
    };
    let text = agenda(&only);
    assert!(
        text.contains("LATER      g-9 \"Tables export\" · hypha update g-9 --status open\n"),
        "{text}"
    );
    assert!(!agenda(&empty(Turn::Plan(lease("a")), true)).contains("LATER"));
}

#[test]
fn a_criterion_of_many_lines_keeps_its_first_line_in_the_planners_goals() {
    let view = Agenda {
        goals: vec![progress(
            "g-1",
            "Line one\nSECOND LINE would look like a section",
            Vec::new(),
        )],
        ..empty(Turn::Plan(lease("a")), true)
    };
    let text = agenda(&view);
    assert!(
        text.contains("GOALS      g-1 \"Tables load\" · when: Line one… (hypha show g-1) · no tasks yet\n"),
        "{text}"
    );
    assert!(!text.contains("SECOND LINE"), "{text}");
}

#[test]
fn a_blocked_task_names_its_blockers_and_a_claim_its_holder_and_lease() {
    let blocked = Blocked {
        task: task("t-5", Status::Open),
        blockers: vec![task("t-4", Status::Open)],
    };
    assert_eq!(waits(&blocked), "t-5 \"Parse\" waits on t-4");
    assert_eq!(holder(&claimed("t-4", "b"), NOW), "b on t-4 \"Parse\" · 12 min left");
}
