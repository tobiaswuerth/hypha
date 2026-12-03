use hypha_domain::answers::Code;
use hypha_domain::kinds::Kind;
use hypha_domain::profiles::{BRIEF, FILE, PLAN, PROFILES, WORK, brief, briefed, filled, fitting};
use hypha_domain::render::jobs::{REMAINING, assigned, idle, left, planned, settled, unfinished};
use hypha_domain::statuses::Status;
use hypha_domain::values::Node;

fn words(line: &[&str]) -> Vec<String> {
    line.iter().map(|word| (*word).to_owned()).collect()
}

#[test]
fn the_state_of_the_project_picks_the_profile_of_a_run() {
    assert_eq!(fitting(true, false), Some(&WORK));
    assert_eq!(fitting(true, true), Some(&WORK));
    assert_eq!(fitting(false, true), Some(&PLAN));
    assert_eq!(fitting(false, false), None);
}

#[test]
fn a_brief_says_who_the_agent_is_what_it_gets_and_how_it_ends() {
    let text = brief(
        &WORK,
        "a",
        "claimed t-0001 with fence 1\nt-0001 task claimed \"Parse tables\"\n\n",
    );
    assert!(
        text.starts_with("You are a. Hypha started you for one job on this project"),
        "{text}"
    );
    assert!(
        text.contains(
            "\n\nYOUR TASK\nclaimed t-0001 with fence 1\nt-0001 task claimed \"Parse tables\"\n\nHOW TO WORK\n- "
        ),
        "{text}"
    );
    assert!(
        text.contains("\n\nHOW TO END\nEnd in one of these ways, then stop:\n- finished: hypha conclude --finding "),
        "{text}"
    );
    assert!(
        text.contains("\n- not finished: hypha conclude --release --done "),
        "{text}"
    );
    assert!(text.ends_with("\"<what blocks you>\"\n"), "{text}");
}

#[test]
fn a_planner_is_told_to_plan_and_to_work_on_nothing() {
    let text = brief(&PLAN, "b", "nothing ready: you plan what comes next\n");
    assert!(
        text.contains("\n\nWHAT TO PLAN\nnothing ready: you plan what comes next\n\nHOW TO WORK\n- Plan only"),
        "{text}"
    );
    assert!(text.contains("\n- Claim no task"), "{text}");
    assert!(text.contains("hypha add question "), "{text}");
}

#[test]
fn every_profile_has_a_name_of_its_own_and_says_how_to_work_and_to_end() {
    let mut names: Vec<&str> = PROFILES.iter().map(|profile| profile.name).collect();
    names.dedup();
    assert_eq!(names, ["work", "plan"]);
    for profile in PROFILES {
        assert!(!profile.summary.is_empty(), "{}", profile.name);
        assert!(!profile.rules.is_empty(), "{}", profile.name);
        assert!(profile.endings.len() >= 2, "{}", profile.name);
    }
}

#[test]
fn a_command_takes_its_brief_as_text_or_as_the_path_of_a_file() {
    let command = words(&["agent", "--prompt", BRIEF, "Read {file} first"]);
    assert_eq!(briefed(&command), Ok(()));
    assert_eq!(
        filled(&command, "Do {file} well", "/p/.hypha/briefs/a.md"),
        [
            "agent",
            "--prompt",
            "Do {file} well",
            "Read /p/.hypha/briefs/a.md first"
        ]
    );
    assert_eq!(briefed(&words(&["agent", FILE])), Ok(()));
}

#[test]
fn a_command_that_takes_no_brief_is_refused_with_the_way_to_give_one() -> Result<(), String> {
    let refused = briefed(&words(&["agent", "--fast"]))
        .err()
        .ok_or("ran without a brief")?;
    assert_eq!(refused.code, Code::Argument);
    assert_eq!(
        refused.message,
        "the command takes no brief: put {brief} where your agent's harness takes its prompt, or {file} for the path \
         of a file that holds it, as in hypha work a -- <harness> \"Read {file} and do what it says\""
    );
    Ok(())
}

#[test]
fn the_terminal_hears_what_a_run_is_for_and_how_it_was_settled() {
    let task = Node::new("t-0001", Kind::Task, "Parse tables");
    assert_eq!(
        assigned("a", &WORK, Some(&task)),
        "a works on t-0001 \"Parse tables\"\n"
    );
    assert_eq!(assigned("a", &PLAN, None), "a plans what comes next\n");
    assert_eq!(idle("a", "nothing ready\n"), "nothing for a to do\nnothing ready\n");
    let done = Node {
        status: Status::Done,
        ..task.clone()
    };
    let dropped = Node {
        status: Status::Dropped,
        ..task.clone()
    };
    assert_eq!(settled("a", &done), "a concluded t-0001\n");
    assert_eq!(settled("a", &dropped), "a dropped t-0001\n");
    assert_eq!(settled("a", &task), "a handed t-0001 back\n");
    assert_eq!(
        left("a", "t-0001"),
        "a left t-0001 without a result: it is handed back with a checkpoint\n"
    );
    assert_eq!(planned("a", 0), "a added nothing to the plan\n");
    assert_eq!(planned("a", 1), "a planned: 1 node added\n");
    assert_eq!(planned("a", 3), "a planned: 3 nodes added\n");
}

#[test]
fn a_run_without_a_result_leaves_a_note_that_fits_a_checkpoint() {
    assert_eq!(
        unfinished("a ended with exit code 1\n"),
        "the run ended before it concluded: a ended with exit code 1"
    );
    let long = unfinished(&"x".repeat(900));
    assert_eq!(long.chars().count(), 400);
    assert!(REMAINING.starts_with("see what the run left"), "{REMAINING}");
}
