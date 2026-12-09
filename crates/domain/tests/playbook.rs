use std::error::Error;

use hypha_domain::answers::Code;
use hypha_domain::playbook::{Playbook, Shelved, describe, named, parse, written};
use hypha_domain::policy::Key;
use hypha_domain::render::playbooks::{CHANGE, NONE, applied, defaulted, exported, initial, listed};

fn book() -> Playbook {
    Playbook {
        policy: vec![(Key::Reviews, 3), (Key::Tasks, 5), (Key::Silent, 5)],
        agents: Some(2),
        runs: Some(40),
        check_seconds: Some(300),
        model: Some("fast".to_owned()),
        roles: vec![
            (
                "work".to_owned(),
                "model: big\narguments:\nactions: show, find, conclude\nminutes: 9\n---\nDo it.\n\nThen stop.\n"
                    .to_owned(),
            ),
            (
                "tidy".to_owned(),
                "Tidy up, then stop.\n  keep this indent\n".to_owned(),
            ),
        ],
        ignored: Vec::new(),
    }
}

fn refusal(text: &str) -> String {
    match parse("mine", text) {
        Err(failure) => failure.message,
        Ok(_) => String::new(),
    }
}

#[test]
fn a_written_playbook_reads_back_as_the_playbook_it_was() -> Result<(), Box<dyn Error>> {
    let text = written(&book());
    assert_eq!(parse("mine", &text)?, book());
    assert!(
        text.contains("[policy]\nreviews = 3\ntasks = 5\nsilent = 5\n"),
        "{text}"
    );
    assert!(
        text.contains("[drive]\nagents = 2\nruns = 40\ncheck_seconds = 300\nmodel = fast\n"),
        "{text}"
    );
    assert!(text.contains("[role work]\n  model: big\n  arguments:\n"), "{text}");
    assert!(text.contains("  Do it.\n\n  Then stop.\n"), "{text}");
    assert!(text.contains("  keep this indent\n") && text.contains("[role tidy]\n  Tidy up, then stop.\n"));
    assert!(text.starts_with("# A playbook:"), "{text}");
    Ok(())
}

#[test]
fn an_empty_playbook_and_one_with_an_empty_model_round_trip_too() -> Result<(), Box<dyn Error>> {
    let empty = Playbook::default();
    assert_eq!(parse("mine", &written(&empty))?, empty);
    let silent = Playbook {
        model: Some(String::new()),
        ..Playbook::default()
    };
    let text = written(&silent);
    assert!(text.contains("[drive]\nmodel =\n"), "{text}");
    assert_eq!(parse("mine", &text)?, silent);
    Ok(())
}

#[test]
fn a_playbook_a_person_wrote_may_hold_comments_blank_lines_and_the_sections_in_any_order() -> Result<(), Box<dyn Error>>
{
    let text = "# mine\n\n[role plan]\n  Plan only.\n\n# aside\n[drive]\nruns=12\n\n[policy]\n  \nreviews = 1\n";
    let made = parse("mine", text)?;
    assert_eq!(made.policy, [(Key::Reviews, 1)]);
    assert_eq!(made.runs, Some(12));
    assert_eq!(made.roles, [("plan".to_owned(), "Plan only.\n".to_owned())]);
    Ok(())
}

#[test]
fn a_broken_playbook_is_refused_with_its_line_and_the_fix() {
    let cases = [
        (
            "reviews = 2\n",
            "playbook mine line 1: a line stands before any section: put a line like [policy], [drive] or [role work] above it",
        ),
        (
            "[policy\n",
            "playbook mine line 1: \"[policy\" has no closing bracket: write the section as [policy], [drive] or [role <name>]",
        ),
        (
            "[limits]\n",
            "playbook mine line 1: [limits] is no section: write [policy], [drive] or [role <name>]",
        ),
        (
            "[role]\n",
            "playbook mine line 1: [role] is no section: write [policy], [drive] or [role <name>]",
        ),
        (
            "[policy]\n[policy]\n",
            "playbook mine line 2: [policy] is there twice: merge the two sections",
        ),
        (
            "[role work]\n  x\n[role work]\n  y\n",
            "playbook mine line 3: [role work] is there twice: merge the two sections",
        ),
        (
            "[policy]\nreviews\n",
            "playbook mine line 2: \"reviews\" sets no key: write key=value, like reviews=3",
        ),
        (
            "[policy]\nlimit = 3\n",
            "playbook mine line 2: no policy key \"limit\": use one of reviews, attempts, silent, tidy_at, tasks, overview",
        ),
        (
            "[policy]\nreviews = 99\n",
            "playbook mine line 2: reviews=99 is not allowed: write a whole number from 0 to 10 (count)",
        ),
        (
            "[policy]\nreviews = 1\nreviews = 2\n",
            "playbook mine line 3: reviews is there twice: remove one of them",
        ),
        (
            "[drive]\nagents\n",
            "playbook mine line 2: \"agents\" sets nothing: write key = value, like agents = 2",
        ),
        (
            "[drive]\ncommand = x\n",
            "playbook mine line 2: \"command\" is no drive setting: use agents, runs, check_seconds or model",
        ),
        (
            "[drive]\nagents = 0\n",
            "playbook mine line 2: agents = 0 is not allowed: write a whole number from 1 to 16",
        ),
        (
            "[drive]\nruns = many\n",
            "playbook mine line 2: runs = many is not allowed: write a whole number from 1 to 10000",
        ),
        (
            "[drive]\ncheck_seconds = 9999\n",
            "playbook mine line 2: check_seconds = 9999 is not allowed: write a whole number from 1 to 3600",
        ),
        (
            "[drive]\nagents = 1\nagents = 2\n",
            "playbook mine line 3: agents is there twice: remove one of them",
        ),
        (
            "[drive]\nmodel = a\nmodel = b\n",
            "playbook mine line 3: model is there twice: remove one of them",
        ),
        (
            "[role chef]\n  x\n",
            "playbook mine line 1: no role chef: use one of plan, work, review, tidy",
        ),
        (
            "[role work]\n",
            "playbook mine line 1: the role work has no lines: indent the lines of its file by two spaces under the section",
        ),
        (
            "[role work]\n  x\ny\n",
            "playbook mine line 3: a line of a role is not indented: indent every line of a role's file by two spaces, or start a new [section]",
        ),
        (
            "[role work]\n  model: m\n  speed: 3\n  ---\n  Go.\n",
            "playbook mine line 1: the file of the work role has the line \"speed: 3\" above its --- line, which is no setting: write model:, arguments:, actions: or minutes: there, then a line --- and the prompt",
        ),
        (
            "[role work]\n  minutes: 0\n  ---\n  Go.\n",
            "playbook mine line 1: the file of the work role says minutes: 0: write a whole number from 1 to 120",
        ),
        (
            "  [policy]\n",
            "playbook mine line 1: an indented line stands outside a role: indent only the lines of a [role <name>] section",
        ),
    ];
    for (text, message) in cases {
        assert_eq!(refusal(text), message, "{text:?}");
    }
}

#[test]
fn a_role_named_twice_is_refused_however_its_headings_space_the_name() {
    assert_eq!(
        refusal("[role work]\n  x\n[role   work]\n  y\n"),
        "playbook mine line 3: [role work] is there twice: merge the two sections"
    );
}

#[test]
fn a_refusal_is_an_argument_failure() {
    let failure = parse("mine", "reviews = 2\n").err().map(|failure| failure.code);
    assert_eq!(failure, Some(Code::Argument));
}

#[test]
fn a_playbook_is_named_by_one_plain_word() {
    assert!(named("fast-2_ok").is_ok());
    for bad in ["", "a b", "../x", "x/y", "a.b", &"x".repeat(33)] {
        let message = named(bad).err().map(|failure| failure.message);
        assert_eq!(
            message,
            Some(format!(
                "{bad:?} cannot name a playbook: use 1 to 32 letters, digits, - or _"
            )),
            "{bad:?}"
        );
    }
}

#[test]
fn a_playbook_describes_itself_in_a_line() {
    assert_eq!(
        describe(&book()),
        "3 limits, drive agents = 2, runs = 40, check_seconds = 300, model = fast, roles work, tidy"
    );
    assert_eq!(describe(&Playbook::default()), "0 limits");
}

#[test]
fn the_list_names_each_playbook_marks_the_default_and_says_what_is_broken() {
    let shelf = [
        Shelved {
            name: "fast".to_owned(),
            default: true,
            book: Some(book()),
            problem: String::new(),
        },
        Shelved {
            name: "old".to_owned(),
            default: false,
            book: None,
            problem: "playbook old line 1: x: y".to_owned(),
        },
    ];
    assert_eq!(
        listed(&shelf),
        format!(
            "PLAYBOOKS  fast (default) · {}\n           old · broken: playbook old line 1: x: y\nCHANGE     {CHANGE}\n",
            describe(&book())
        )
    );
    assert_eq!(listed(&[]), format!("PLAYBOOKS  {NONE}\nCHANGE     {CHANGE}\n"));
}

#[test]
fn the_answers_say_what_was_saved_applied_and_made_the_default() {
    let said = describe(&book());
    assert_eq!(
        exported("fast", &book()),
        format!("saved this project's setup as playbook fast: {said}\n")
    );
    assert_eq!(applied("fast", &book()), format!("applied playbook fast: {said}\n"));
    assert_eq!(
        initial("fast", &book()),
        format!("applied the default playbook fast: {said}\n")
    );
    assert_eq!(
        defaulted("fast"),
        "playbook fast is now the default: hypha init applies it to a new project\n"
    );
}

#[test]
fn a_key_taken_out_of_the_policy_is_ignored_with_the_rest_applied_and_said_once() -> Result<(), Box<dyn Error>> {
    let book = parse("old", "[policy]\nobstacles = 3\nreviews = 3\nobstacles = 1\n")?;
    assert_eq!(book.policy, [(Key::Reviews, 3)]);
    assert_eq!(book.ignored, ["obstacles"]);
    assert!(describe(&book).contains("ignored obstacles, which Hypha does not have any more"));
    assert!(!written(&book).contains("obstacles"));
    Ok(())
}

#[test]
fn a_role_taken_out_is_ignored_with_its_lines_and_the_rest_of_the_playbook_applies() -> Result<(), Box<dyn Error>> {
    let text = "[policy]\nreviews = 3\n\n[role decide]\n  model: big\n  ---\n  Decide.\n\n[role rethink]\n  Think.\n\n[role tidy]\n  Tidy up.\n";
    let book = parse("old", text)?;
    assert_eq!(book.policy, [(Key::Reviews, 3)]);
    assert_eq!(book.roles, [("tidy".to_owned(), "Tidy up.\n".to_owned())]);
    assert_eq!(book.ignored, ["role decide", "role rethink"]);
    assert!(describe(&book).contains("ignored role decide, role rethink, which Hypha does not have any more"));
    let twice = refusal("[role decide]\n  x\n[role decide]\n  y\n");
    assert_eq!(
        twice,
        "playbook mine line 3: [role decide] is there twice: merge the two sections"
    );
    let loose = refusal("[role rethink]\n  x\nstray\n");
    assert!(loose.contains("a line of a role is not indented"), "{loose}");
    Ok(())
}
