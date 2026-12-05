use hypha_domain::render::runs::{absent, asked, busy, clock, deadline, ended, out_of_time, running, stopped};
use hypha_domain::values::Run;

#[test]
fn a_run_says_how_its_command_ended() {
    assert_eq!(ended("a", Some(0)), "a ended with exit code 0\n");
    assert_eq!(ended("a", Some(3)), "a ended with exit code 3\n");
    assert_eq!(ended("a", None), "a ended by a signal\n");
    assert_eq!(stopped("a"), "stopped a: hypha stop ended its command\n");
    assert_eq!(
        out_of_time("a", 5),
        "a ran out of its 5 min: Hypha ended its command and every process it started\n"
    );
}

#[test]
fn a_run_ends_its_minutes_after_it_started() {
    assert_eq!(deadline(1_000, 5), 1_300);
    assert_eq!(deadline(i64::MAX, 5), i64::MAX);
}

#[test]
fn every_answer_in_a_run_says_the_time_left_and_to_end_once_a_fifth_is_left() {
    assert_eq!(clock(1_000, 5, 1_000), "TIME LEFT  5 of 5 min\n");
    assert_eq!(clock(1_000, 5, 1_119), "TIME LEFT  4 of 5 min\n");
    assert_eq!(clock(1_000, 5, 1_239), "TIME LEFT  2 of 5 min\n");
    let ending = "end now as your brief says, with what you have";
    assert_eq!(clock(1_000, 5, 1_240), format!("TIME LEFT  60 s of 5 min: {ending}\n"));
    assert_eq!(clock(1_000, 5, 1_299), format!("TIME LEFT  1 s of 5 min: {ending}\n"));
    assert_eq!(clock(1_000, 5, 1_400), format!("TIME LEFT  0 s of 5 min: {ending}\n"));
}

#[test]
fn each_answer_about_a_run_names_the_command_that_goes_on() {
    let run = Run {
        name: "a".to_owned(),
        command: "agent".to_owned(),
        started_at: 100,
        until: 130,
        stop: false,
    };
    assert_eq!(
        busy(&run, 400),
        "a runs already: agent, started 5 min ago: hypha stop a ends it, or pick another name"
    );
    assert_eq!(running("a", "agent"), "running a: agent (hypha stop a ends it)\n");
    assert_eq!(asked("a"), "asked a's run to stop: its command ends within seconds\n");
    assert_eq!(absent("a"), "no run of a: hypha status lists the agents that run");
}
