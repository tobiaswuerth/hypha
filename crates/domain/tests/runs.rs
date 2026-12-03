use hypha_domain::render::runs::{absent, asked, busy, ended, running, stopped};
use hypha_domain::values::Run;

#[test]
fn a_run_says_how_its_command_ended() {
    assert_eq!(ended("a", Some(0)), "a ended with exit code 0\n");
    assert_eq!(ended("a", Some(3)), "a ended with exit code 3\n");
    assert_eq!(ended("a", None), "a ended by a signal\n");
    assert_eq!(stopped("a"), "stopped a: hypha stop ended its command\n");
}

#[test]
fn each_answer_about_a_run_names_the_command_that_goes_on() {
    let run = Run {
        name: "a".to_owned(),
        command: "claude".to_owned(),
        started_at: 100,
        until: 130,
        stop: false,
    };
    assert_eq!(
        busy(&run, 400),
        "a runs already: claude, started 5 min ago: hypha stop a ends it, or pick another name"
    );
    assert_eq!(running("a", "claude"), "running a: claude (hypha stop a ends it)\n");
    assert_eq!(
        asked("a"),
        "asked a's run to stop: hypha run ends its command within seconds\n"
    );
    assert_eq!(absent("a"), "no run of a: hypha run a -- <command> starts one");
}
