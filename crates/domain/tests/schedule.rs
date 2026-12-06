use hypha_domain::limits::SUMMARY_AFTER;
use hypha_domain::planning::{PLAN, Turn};
use hypha_domain::policy::{Key, USUAL};
use hypha_domain::schedule::{
    Limits, MOST_HELD, Picture, QuietRuns, Tick, holding, holds, names, paused, planning_hold, schedule, silenced,
    started, still, unstarted, worker,
};
use hypha_domain::states::TaskState;
use hypha_domain::values::Lease;

fn list(items: &[&str]) -> Vec<String> {
    items.iter().map(|name| (*name).to_owned()).collect()
}

fn picture(live: &[&str], ready: usize, plannable: bool, spent: usize) -> Picture {
    Picture {
        live: list(live),
        ready,
        plannable,
        reviewable: false,
        spent,
        jobs: 0,
        open: 1,
        silent: 0,
        messy: 0,
        lag: 0,
        tidying: false,
    }
}

#[test]
fn the_scheduler_stops_starting_after_runs_that_never_called_hypha() {
    assert_eq!(USUAL.silent, 3);
    let mut seen = picture(&[], 5, true, 4);
    seen.silent = 2;
    assert_eq!(schedule(&seen, &TWO), Tick::Start(list(&["a1", "a2"])));
    seen.silent = 3;
    assert_eq!(schedule(&seen, &TWO), Tick::Silenced);
    let patient = USUAL.with(Key::Silent, 4);
    assert_eq!(
        schedule(&seen, &Limits { policy: patient, ..TWO }),
        Tick::Start(list(&["a1", "a2"]))
    );
    seen.silent = 1;
    assert_eq!(
        schedule(
            &seen,
            &Limits {
                policy: USUAL.with(Key::Silent, 1),
                ..TWO
            }
        ),
        Tick::Silenced
    );
    assert_eq!(
        silenced(3),
        "stopped: the last 3 runs ended without one call to Hypha, so their agents did not get their brief or could \
         not reach Hypha. Read a run's trace in the view, fix the command (it passes the brief best as {brief}), then \
         press Start"
    );
}

const THREE: Limits = Limits {
    workers: 3,
    runs: 10,
    policy: USUAL,
};

const TWO: Limits = Limits {
    workers: 2,
    runs: 10,
    policy: USUAL,
};

#[test]
fn agent_names_count_on_from_the_jobs_so_far_and_skip_the_live_ones() {
    let mut seen = picture(&["a3"], 0, false, 0);
    seen.jobs = 2;
    assert_eq!(names(&seen, 3), ["a4", "a5", "a6"]);
    seen.live = list(&["a4"]);
    assert_eq!(names(&seen, 2), ["a3", "a5"]);
    assert_eq!(names(&seen, 0), Vec::<String>::new());
}

#[test]
fn a_free_slot_starts_for_each_ready_task_and_for_a_plan_that_is_due() {
    assert_eq!(
        schedule(&picture(&[], 5, false, 0), &TWO),
        Tick::Start(list(&["a1", "a2"]))
    );
    assert_eq!(
        schedule(&picture(&["a1"], 5, false, 0), &TWO),
        Tick::Start(list(&["a2"]))
    );
    assert_eq!(schedule(&picture(&[], 1, false, 0), &TWO), Tick::Start(list(&["a1"])));
    assert_eq!(schedule(&picture(&["b"], 0, true, 0), &TWO), Tick::Start(list(&["a1"])));
    assert_eq!(
        schedule(&picture(&[], 1, true, 0), &TWO),
        Tick::Start(list(&["a1", "a2"]))
    );
}

#[test]
fn a_review_that_is_due_counts_as_demand() {
    let mut seen = picture(&[], 0, false, 0);
    seen.reviewable = true;
    assert_eq!(schedule(&seen, &TWO), Tick::Start(list(&["a1"])));
}

#[test]
fn a_mess_calls_one_tidy_run_only_when_nothing_else_is_due_and_nobody_runs() {
    let mut seen = picture(&[], 0, false, 0);
    seen.messy = USUAL.tidy_at;
    assert!(seen.quiet());
    assert_eq!(schedule(&seen, &TWO), Tick::Start(list(&["a1"])));
    seen.messy = USUAL.tidy_at - 1;
    assert_eq!(schedule(&seen, &TWO), Tick::Still(1));
    assert_eq!(
        schedule(
            &seen,
            &Limits {
                policy: USUAL.with(Key::TidyAt, 4),
                ..TWO
            }
        ),
        Tick::Start(list(&["a1"])),
        "the policy tidies from four items"
    );
    seen.messy = USUAL.tidy_at;
    seen.ready = 1;
    assert!(!seen.quiet());
    assert_eq!(schedule(&seen, &TWO), Tick::Start(list(&["a1"])));
    seen.ready = 0;
    seen.plannable = true;
    assert!(!seen.quiet());
    assert_eq!(schedule(&seen, &TWO), Tick::Start(list(&["a1"])));
    seen.plannable = false;
    seen.reviewable = true;
    assert!(!seen.quiet());
    assert_eq!(schedule(&seen, &TWO), Tick::Start(list(&["a1"])));
    seen.reviewable = false;
    seen.live = list(&["a1"]);
    assert!(!seen.quiet());
    assert_eq!(schedule(&seen, &TWO), Tick::Rest);
}

#[test]
fn a_busy_project_does_not_tidy_a_small_mess_but_starts_one_tidy_run_beside_the_others_for_a_large_one() {
    let mut seen = picture(&["a1"], 1, false, 0);
    seen.messy = USUAL.tidy_at;
    assert_eq!(
        schedule(&seen, &THREE),
        Tick::Start(list(&["a2"])),
        "the ready task takes the slot"
    );
    seen.ready = 0;
    assert_eq!(
        schedule(&seen, &THREE),
        Tick::Rest,
        "a small mess waits until nothing else runs"
    );
    seen.messy = USUAL.tidy_at * 2 - 1;
    assert_eq!(schedule(&seen, &THREE), Tick::Rest);
    seen.messy = USUAL.tidy_at * 2;
    assert_eq!(
        schedule(&seen, &THREE),
        Tick::Start(list(&["a2"])),
        "a large mess takes a free slot"
    );
    seen.ready = 1;
    assert_eq!(
        schedule(&seen, &THREE),
        Tick::Start(list(&["a2", "a3"])),
        "beside the ready task, which keeps its own slot"
    );
    seen.tidying = true;
    seen.live = list(&["a1", "a2"]);
    assert_eq!(
        schedule(&seen, &THREE),
        Tick::Start(list(&["a3"])),
        "no second tidy run: only the task starts"
    );
    seen.ready = 0;
    assert_eq!(
        schedule(&seen, &THREE),
        Tick::Rest,
        "no second tidy run beside the first"
    );
}

#[test]
fn an_area_far_behind_its_summary_makes_a_large_mess_too() {
    let mut seen = picture(&["a1"], 0, false, 0);
    seen.messy = 1;
    seen.lag = SUMMARY_AFTER.value * 2 - 1;
    assert_eq!(schedule(&seen, &THREE), Tick::Rest);
    seen.lag = SUMMARY_AFTER.value * 2;
    assert_eq!(schedule(&seen, &THREE), Tick::Start(list(&["a2"])));
    let paused = Picture { spent: 10, ..seen };
    assert_eq!(schedule(&paused, &THREE), Tick::Paused);
}

#[test]
fn a_tidy_run_that_is_due_is_paused_with_the_other_runs_once_they_are_spent() {
    let mut seen = picture(&[], 0, false, 10);
    seen.messy = USUAL.tidy_at;
    assert_eq!(schedule(&seen, &TWO), Tick::Paused);
}

#[test]
fn the_scheduler_rests_without_a_free_slot_and_stays_still_without_demand() {
    assert_eq!(schedule(&picture(&["a1", "a2"], 3, true, 0), &TWO), Tick::Rest);
    assert_eq!(
        schedule(&picture(&[], 3, false, 0), &Limits { workers: 0, ..TWO }),
        Tick::Rest
    );
    assert_eq!(schedule(&picture(&["a1"], 0, false, 0), &TWO), Tick::Rest);
    assert_eq!(schedule(&picture(&[], 0, false, 0), &TWO), Tick::Still(1));
}

#[test]
fn the_runs_of_one_start_are_counted_and_the_scheduler_pauses_when_they_are_spent() {
    assert_eq!(schedule(&picture(&[], 5, false, 9), &TWO), Tick::Start(list(&["a1"])));
    assert_eq!(schedule(&picture(&[], 5, false, 10), &TWO), Tick::Paused);
    assert_eq!(schedule(&picture(&["a1"], 0, true, 12), &TWO), Tick::Paused);
    assert_eq!(schedule(&picture(&[], 0, false, 10), &TWO), Tick::Still(1));
}

#[test]
fn a_worker_is_started_as_hypha_work_with_its_name() {
    assert_eq!(worker("/bin/hypha", "a1"), ["/bin/hypha", "work", "a1"]);
}

#[test]
fn the_view_hears_what_the_scheduler_started_and_why_it_stopped_starting() {
    assert_eq!(started(&list(&["a1", "a2"])), "started a1, a2");
    assert_eq!(
        paused(&TWO),
        "paused after 10 runs, with work left: press Start in the view, or run hypha drive --start, for 10 more"
    );
    assert_eq!(unstarted("a1", "no such file"), "a1 did not start: no such file");
}

#[test]
fn a_scheduler_that_waits_says_what_holds_the_open_goals() {
    assert_eq!(
        still(0, &[]),
        "no goal is open: add the next one in the view, or with hypha add goal"
    );
    assert_eq!(
        still(
            2,
            &list(&["t-0001 is later", "planning has nothing new since its last round"])
        ),
        "waits for you: t-0001 is later, planning has nothing new since its last round. Answer what the view lists \
         under Needs you, give a hint, or press Start to plan anew"
    );
    let fault = still(2, &[]);
    assert!(
        fault.starts_with("waits, though nothing holds the open goals: that is a fault of Hypha"),
        "{fault}"
    );
}

#[test]
fn a_task_that_is_not_ready_says_what_holds_it() {
    let said = |state: &TaskState| holds("t-0001", state, &QuietRuns::new());
    assert_eq!(
        said(&TaskState::Running("a1".to_owned())).as_deref(),
        Some("t-0001 is held by a1")
    );
    assert_eq!(
        said(&TaskState::Waits(list(&["t-0002", "g-0003"]))).as_deref(),
        Some("t-0001 waits on t-0002 and g-0003")
    );
    assert_eq!(
        said(&TaskState::Deadlocked(list(&["t-0002", "g-0003"]))).as_deref(),
        Some("t-0001 is deadlocked with t-0002 and g-0003")
    );
    assert_eq!(
        said(&TaskState::Stuck(2)).as_deref(),
        Some("t-0001 is stuck after 2 runs without a result: a planner splits, changes or drops it, or you do")
    );
    assert_eq!(
        said(&TaskState::Planning).as_deref(),
        Some("t-0001 waits for a planner to split it")
    );
    assert_eq!(said(&TaskState::Moot).as_deref(), Some("t-0001 is moot"));
    assert_eq!(said(&TaskState::Later).as_deref(), Some("t-0001 is later"));
    for state in [
        TaskState::Ready,
        TaskState::Review(1),
        TaskState::Done,
        TaskState::Dropped,
    ] {
        assert_eq!(said(&state), None, "{state:?}");
    }
}

#[test]
fn the_planning_turn_is_named_when_it_holds_the_scheduler_back() {
    let lease = Lease {
        name: PLAN.to_owned(),
        owner: "a1".to_owned(),
        until: 700,
        seq: 3,
    };
    assert_eq!(
        planning_hold(&Turn::Busy(lease.clone()), 100, &QuietRuns::new()).as_deref(),
        Some("planning is held by a1 (10 min left)")
    );
    assert_eq!(
        planning_hold(&Turn::Idle(lease.clone()), 100, &QuietRuns::new()).as_deref(),
        Some("planning has nothing new since its last round")
    );
    assert_eq!(planning_hold(&Turn::Plan(lease), 100, &QuietRuns::new()), None);
}

#[test]
fn only_the_first_tasks_are_named_and_the_planning_turn_comes_last() {
    let tasks = list(&[
        "t-1 is later",
        "t-2 is later",
        "t-3 is later",
        "t-4 is later",
        "t-5 is later",
    ]);
    assert_eq!(MOST_HELD, 3);
    assert_eq!(
        holding(tasks, Some("planning is held by a1 (10 min left)".to_owned())),
        list(&[
            "t-1 is later",
            "t-2 is later",
            "t-3 is later",
            "and 2 more",
            "planning is held by a1 (10 min left)"
        ])
    );
    assert_eq!(holding(list(&["t-1 is later"]), None), list(&["t-1 is later"]));
}

#[test]
fn a_task_or_the_planning_turn_held_by_a_run_gone_quiet_says_when_it_is_free_again() {
    let quiet = QuietRuns::from([("a4".to_owned(), 45)]);
    assert_eq!(
        holds("t-gyzr", &TaskState::Running("a4".to_owned()), &quiet).as_deref(),
        Some("t-gyzr is held by a4, whose run went quiet: free again in about 45 s")
    );
    assert_eq!(
        holds("t-gyzr", &TaskState::Running("a5".to_owned()), &quiet).as_deref(),
        Some("t-gyzr is held by a5")
    );
    let lease = Lease {
        name: PLAN.to_owned(),
        owner: "a4".to_owned(),
        until: 700,
        seq: 3,
    };
    assert_eq!(
        planning_hold(&Turn::Busy(lease), 100, &quiet).as_deref(),
        Some("planning is held by a4, whose run went quiet: free again in about 45 s")
    );
}
