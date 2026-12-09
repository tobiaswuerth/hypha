use hypha_domain::limits::SUMMARY_AFTER;
use hypha_domain::policy::{Key, USUAL};
use hypha_domain::schedule::{
    Limits, Picture, Planning, Tick, names, paused, schedule, silenced, started, unstarted, worker,
};

fn list(items: &[&str]) -> Vec<String> {
    items.iter().map(|name| (*name).to_owned()).collect()
}

fn picture(live: &[&str], ready: usize, plannable: bool, spent: usize) -> Picture {
    Picture {
        live: list(live),
        ready,
        planning: if plannable { Planning::Due } else { Planning::Not },
        reviews: 0,
        spent,
        jobs: 0,
        open: 1,
        silent: 0,
        messy: 0,
        lag: 0,
        overview: false,
        tidying: false,
        unheard: 0,
    }
}

#[test]
fn the_scheduler_stops_starting_after_runs_that_never_called_hypha() {
    assert_eq!(USUAL.silent, 3);
    let mut seen = picture(&[], 5, true, 4);
    seen.silent = 2;
    assert_eq!(schedule(&seen, &TWO), Tick::Start(list(&["a1"])));
    seen.silent = 3;
    assert_eq!(schedule(&seen, &TWO), Tick::Silenced);
    let patient = USUAL.with(Key::Silent, 4);
    assert_eq!(
        schedule(&seen, &Limits { policy: patient, ..TWO }),
        Tick::Start(list(&["a1"]))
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

#[test]
fn no_more_runs_start_than_could_still_end_silent_before_the_limit_while_the_live_ones_are_unheard() {
    let five = Limits { workers: 5, ..TWO };
    let mut seen = picture(&["a1", "a2"], 5, false, 0);
    seen.unheard = 2;
    assert_eq!(schedule(&seen, &five), Tick::Start(list(&["a3"])));
    seen.silent = 1;
    assert_eq!(schedule(&seen, &five), Tick::Rest);
    seen.unheard = 0;
    assert_eq!(schedule(&seen, &five), Tick::Start(list(&["a3", "a4"])));
    seen.silent = 0;
    assert_eq!(schedule(&seen, &five), Tick::Start(list(&["a3", "a4", "a5"])));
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
fn each_task_awaiting_review_counts_as_demand_of_its_own() {
    let mut seen = picture(&[], 0, false, 0);
    seen.reviews = 1;
    assert_eq!(schedule(&seen, &TWO), Tick::Start(list(&["a1"])));
    seen.reviews = 3;
    assert_eq!(schedule(&seen, &THREE), Tick::Start(list(&["a1", "a2", "a3"])));
    assert_eq!(schedule(&seen, &TWO), Tick::Start(list(&["a1", "a2"])));
}

#[test]
fn a_planner_takes_a_slot_only_while_the_ready_tasks_and_reviews_leave_one_free() {
    let mut seen = picture(&["b"], 1, false, 0);
    seen.planning = Planning::Welcome;
    assert_eq!(schedule(&seen, &THREE), Tick::Start(list(&["a1", "a2"])));
    assert_eq!(
        schedule(&seen, &TWO),
        Tick::Start(list(&["a1"])),
        "the ready task fills the slot"
    );
    seen.reviews = 1;
    assert_eq!(
        schedule(&seen, &THREE),
        Tick::Start(list(&["a1", "a2"])),
        "the review fills it"
    );
    seen.planning = Planning::Due;
    assert_eq!(
        schedule(&seen, &THREE),
        Tick::Start(list(&["a1", "a2"])),
        "a plan that is due waits for no slot"
    );
    seen.reviews = 0;
    seen.planning = Planning::Welcome;
    seen.ready = 0;
    seen.messy = USUAL.tidy_at;
    assert_eq!(
        schedule(&seen, &THREE),
        Tick::Start(list(&["a1", "a2"])),
        "a planner and a tidy run share what is free"
    );
    assert_eq!(schedule(&seen, &TWO), Tick::Start(list(&["a1"])), "the planner first");
}

#[test]
fn a_mess_calls_one_tidy_run_into_a_slot_that_nothing_else_takes() {
    let mut seen = picture(&[], 0, false, 0);
    seen.messy = USUAL.tidy_at;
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
    seen.ready = 2;
    assert_eq!(schedule(&seen, &TWO), Tick::Start(list(&["a1", "a2"])));
    seen.ready = 0;
    seen.planning = Planning::Due;
    seen.reviews = 1;
    assert_eq!(schedule(&seen, &TWO), Tick::Start(list(&["a1", "a2"])));
    seen.planning = Planning::Not;
    seen.reviews = 0;
    seen.live = list(&["a1", "a2"]);
    assert_eq!(schedule(&seen, &TWO), Tick::Rest);
}

#[test]
fn a_busy_project_tidies_a_small_mess_in_a_spare_slot_and_a_large_one_beside_the_others() {
    let mut seen = picture(&["a1"], 1, false, 0);
    seen.messy = USUAL.tidy_at;
    assert_eq!(
        schedule(&seen, &THREE),
        Tick::Start(list(&["a2", "a3"])),
        "the ready task takes one free slot and a tidy run the other"
    );
    seen.ready = 2;
    assert_eq!(
        schedule(&seen, &THREE),
        Tick::Start(list(&["a2", "a3"])),
        "a small mess waits while the ready tasks take every free slot"
    );
    seen.messy = USUAL.tidy_at * 2 - 1;
    assert_eq!(schedule(&seen, &THREE), Tick::Start(list(&["a2", "a3"])));
    seen.ready = 0;
    seen.messy = USUAL.tidy_at - 1;
    assert_eq!(
        schedule(&seen, &THREE),
        Tick::Rest,
        "too small a mess leaves the slots free"
    );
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
fn a_planner_or_tidy_run_that_only_fills_free_slots_wants_none_while_every_agent_runs() {
    let mut seen = picture(&["a1", "a2"], 0, false, 10);
    seen.planning = Planning::Welcome;
    seen.messy = USUAL.tidy_at;
    assert_eq!(
        schedule(&seen, &TWO),
        Tick::Rest,
        "nothing waits, so the spent runs do not pause it"
    );
    seen.ready = 1;
    assert_eq!(schedule(&seen, &TWO), Tick::Paused);
}

#[test]
fn a_summary_of_the_project_that_is_due_calls_a_tidy_run_ahead_of_the_spare_slots_but_not_beside_another() {
    let mut seen = picture(&[], 0, false, 0);
    seen.overview = true;
    assert_eq!(schedule(&seen, &TWO), Tick::Start(list(&["a1"])));
    seen.ready = 1;
    assert_eq!(schedule(&seen, &TWO), Tick::Start(list(&["a1", "a2"])));
    seen.tidying = true;
    seen.live = list(&["a1"]);
    assert_eq!(schedule(&seen, &TWO), Tick::Start(list(&["a2"])));
    seen.ready = 0;
    assert_eq!(schedule(&seen, &TWO), Tick::Rest);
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
