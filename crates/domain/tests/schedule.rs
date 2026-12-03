use hypha_domain::schedule::{Limits, Picture, Tick, failed, paused, schedule, slots, started, worker};

fn names(list: &[&str]) -> Vec<String> {
    list.iter().map(|name| (*name).to_owned()).collect()
}

fn picture(live: &[&str], ready: usize, plannable: bool, spent: usize) -> Picture {
    Picture {
        live: names(live),
        ready,
        plannable,
        spent,
    }
}

const TWO: Limits = Limits { workers: 2, runs: 10 };

#[test]
fn every_worker_has_a_slot_with_a_name_of_its_own() {
    assert_eq!(slots(3), ["w1", "w2", "w3"]);
    assert_eq!(slots(0), Vec::<String>::new());
}

#[test]
fn a_free_slot_starts_for_each_ready_task_and_for_a_plan_that_is_due() {
    assert_eq!(
        schedule(&picture(&[], 5, false, 0), &TWO),
        Tick::Start(names(&["w1", "w2"]))
    );
    assert_eq!(
        schedule(&picture(&["w1"], 5, false, 0), &TWO),
        Tick::Start(names(&["w2"]))
    );
    assert_eq!(schedule(&picture(&[], 1, false, 0), &TWO), Tick::Start(names(&["w1"])));
    assert_eq!(
        schedule(&picture(&["b", "w2"], 0, true, 0), &TWO),
        Tick::Start(names(&["w1"]))
    );
    assert_eq!(
        schedule(&picture(&[], 1, true, 0), &TWO),
        Tick::Start(names(&["w1", "w2"]))
    );
}

#[test]
fn the_scheduler_rests_without_work_or_without_a_free_slot() {
    assert_eq!(schedule(&picture(&[], 0, false, 0), &TWO), Tick::Rest);
    assert_eq!(schedule(&picture(&["w1", "w2"], 3, true, 0), &TWO), Tick::Rest);
    assert_eq!(
        schedule(&picture(&[], 3, false, 0), &Limits { workers: 0, runs: 10 }),
        Tick::Rest
    );
}

#[test]
fn the_runs_of_one_start_are_counted_and_the_scheduler_pauses_when_they_are_spent() {
    assert_eq!(schedule(&picture(&[], 5, false, 9), &TWO), Tick::Start(names(&["w1"])));
    assert_eq!(schedule(&picture(&[], 5, false, 10), &TWO), Tick::Paused);
    assert_eq!(schedule(&picture(&["w1"], 0, true, 12), &TWO), Tick::Paused);
    assert_eq!(schedule(&picture(&[], 0, false, 10), &TWO), Tick::Rest);
}

#[test]
fn a_worker_is_started_as_hypha_work_with_the_command_behind_it() {
    let command = names(&["agent", "--prompt", "{brief}"]);
    assert_eq!(
        worker("/bin/hypha", "w1", &command),
        ["/bin/hypha", "work", "w1", "--", "agent", "--prompt", "{brief}"]
    );
}

#[test]
fn the_terminal_hears_what_the_scheduler_started_and_why_it_stopped_starting() {
    assert_eq!(started(&names(&["w1", "w2"])), "hypha serve: started w1, w2\n");
    assert_eq!(
        paused(&TWO),
        "hypha serve: paused after 10 runs, with work left: stop it and start hypha serve again to go on, with --runs \
         for more\n"
    );
    assert_eq!(
        failed("no project in /p or above it"),
        "hypha serve: no project in /p or above it\n"
    );
}
