use hypha_domain::answers::Code;
use hypha_domain::proofs::{
    Exit, MOST_COMMAND_CHARS, MOST_SAID_CHARS, Proof, command, due, failed_since, outcome, started,
};
use hypha_domain::render::proofs::{failed, held_back, met, not_a_goal, only_human, set, told};

const EVERY: i64 = 60;

#[test]
fn a_check_runs_when_set_and_again_once_something_changed_and_a_minute_passed() {
    let fresh = Proof::new("g-0001", "cargo test");
    assert!(due(&fresh, 5, 1_000, EVERY));
    let begun = Proof {
        seq: 5,
        at: 1_000,
        ..fresh
    };
    assert!(started(&begun));
    let run = Proof {
        said: "exit 1".to_owned(),
        ..begun.clone()
    };
    assert!(!started(&run));
    assert!(!due(&run, 5, 9_000, EVERY));
    assert!(!due(&run, 6, 1_000 + EVERY - 1, EVERY));
    assert!(due(&run, 6, 1_000 + EVERY, EVERY));
    assert!(!due(&begun, 5, 1_000 + EVERY - 1, EVERY));
    assert!(due(&begun, 5, 1_000 + EVERY, EVERY));
    assert!(
        due(&run, 6, 1_000 + 10, 10),
        "the policy asks for a check every ten seconds"
    );
    assert!(!due(&run, 6, 1_000 + 10, 11));
}

#[test]
fn a_check_that_failed_since_a_moment_is_news_and_one_that_passed_or_runs_is_not() {
    let failed = Proof {
        seq: 5,
        at: 1_000,
        said: "exit 1".to_owned(),
        ..Proof::new("g-0001", "cargo test")
    };
    assert!(failed_since(std::slice::from_ref(&failed), 1_000));
    assert!(!failed_since(std::slice::from_ref(&failed), 1_001));
    let passed = Proof {
        passed: true,
        ..failed.clone()
    };
    let running = Proof {
        said: String::new(),
        ..failed
    };
    assert!(!failed_since(&[passed, running, Proof::new("g-0002", "true")], 0));
}

#[test]
fn a_check_is_one_line_of_at_most_its_length() -> Result<(), String> {
    assert_eq!(command("  cargo test  "), Ok("cargo test".to_owned()));
    let long = "x".repeat(MOST_COMMAND_CHARS + 1);
    for wrong in ["", "   ", "cargo test\nrm x", long.as_str()] {
        let refused = command(wrong).err().ok_or("took a bad check")?;
        assert_eq!(refused.code, Code::Argument);
        assert!(refused.message.contains("--check"), "{}", refused.message);
    }
    Ok(())
}

#[test]
fn what_a_check_said_keeps_its_end_and_how_it_ended() {
    assert_eq!(outcome(Exit::Code(0), "ok\n"), (true, "exit 0: ok".to_owned()));
    assert_eq!(outcome(Exit::Code(2), "  "), (false, "exit 2".to_owned()));
    assert_eq!(
        outcome(Exit::Signal, "segfault\n"),
        (false, "ended by a signal: segfault".to_owned())
    );
    let (passed, said) = outcome(Exit::Late, &format!("start {}end\n", "y".repeat(2 * MOST_SAID_CHARS)));
    assert!(!passed);
    assert!(said.starts_with("ran out of time: …"), "{said}");
    assert!(said.ends_with("yend"), "{said}");
    assert!(said.chars().count() <= MOST_SAID_CHARS + 20, "{said}");
}

#[test]
fn a_check_reads_as_not_run_passed_or_failed_with_what_it_said() {
    let fresh = Proof::new("g-0001", "cargo test");
    assert_eq!(told(&fresh, 500), "check `cargo test` not run yet");
    let passed = Proof {
        seq: 3,
        at: 470,
        passed: true,
        said: "exit 0: 12 passed".to_owned(),
        ..fresh.clone()
    };
    assert_eq!(told(&passed, 500), "check `cargo test` passed just now");
    let broken = Proof {
        seq: 3,
        at: 200,
        said: "exit 1: test parse ... FAILED".to_owned(),
        ..fresh
    };
    assert_eq!(
        told(&broken, 500),
        "check `cargo test` failed 5 min ago: exit 1: test parse ... FAILED"
    );
    let running = Proof {
        seq: 3,
        at: 380,
        ..Proof::new("g-0001", "cargo test")
    };
    assert_eq!(
        told(&running, 500),
        "check `cargo test` started 2 min ago, no outcome yet"
    );
}

#[test]
fn an_agent_hears_why_it_may_not_mark_a_checked_goal_or_set_a_check() {
    assert_eq!(
        held_back("g-0001", "cargo test"),
        "g-0001 has a check, so Hypha marks it met once `cargo test` passes: add a finding with what should make it \
         pass, and Hypha runs the check after the next change"
    );
    assert_eq!(
        only_human(),
        "only the human sets the check of a goal: an agent says in a finding which command would show it"
    );
    assert_eq!(
        not_a_goal("task"),
        "a task takes no --check: only a goal does, with the command whose exit code 0 shows it is reached"
    );
    assert_eq!(
        set("cargo test"),
        "check set: `cargo test`; Hypha runs it and marks the goal met once it passes"
    );
    assert_eq!(met("g-0001"), "the check of g-0001 passed, so it is met");
    assert_eq!(failed("g-0001", "exit 1: no"), "the check of g-0001 failed: exit 1: no");
}
