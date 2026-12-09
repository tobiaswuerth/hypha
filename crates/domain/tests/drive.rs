use hypha_domain::answers::Code;
use hypha_domain::drive::{
    AGENTS, CHECK_SECONDS, COMMAND, Drive, MODEL, MOST_AGENTS, MOST_NAME_CHARS, ON, RUNS, SAID, SAID_AT, SINCE,
    USUAL_CHECK_SECONDS, agent_name, count, drive, fits, one_line, startable, words,
};
use hypha_domain::fields::caller;
use hypha_domain::render::drive::{NO_COMMAND, NO_MODEL, OFF, driven};

fn settings(pairs: &[(&str, &str)]) -> Vec<(String, String)> {
    pairs
        .iter()
        .map(|(name, value)| ((*name).to_owned(), (*value).to_owned()))
        .collect()
}

#[test]
fn a_project_without_settings_drives_nothing() {
    let usual = drive(&[]);
    assert_eq!(usual, Drive::default());
    assert!(!usual.on);
    assert_eq!(usual.agents, 1);
    assert_eq!(usual.runs, 30);
}

#[test]
fn the_settings_of_a_project_make_its_drive() {
    let made = drive(&settings(&[
        (ON, "1"),
        (AGENTS, "3"),
        (RUNS, "50"),
        (SINCE, "700"),
        (COMMAND, "agent {file}"),
        (MODEL, "small"),
        (SAID, "paused"),
        (SAID_AT, "710"),
        (CHECK_SECONDS, "300"),
    ]));
    assert_eq!(
        made,
        Drive {
            on: true,
            agents: 3,
            runs: 50,
            since: 700,
            command: "agent {file}".to_owned(),
            model: "small".to_owned(),
            said: "paused".to_owned(),
            said_at: 710,
            check_seconds: 300,
        }
    );
    assert_eq!(drive(&[]).check_seconds, USUAL_CHECK_SECONDS);
    assert_eq!(USUAL_CHECK_SECONDS, 120);
}

#[test]
fn a_setting_that_is_no_number_falls_back_to_the_usual_one() {
    let made = drive(&settings(&[
        (ON, "0"),
        (AGENTS, "many"),
        (RUNS, ""),
        (SINCE, "x"),
        (SAID_AT, "-"),
    ]));
    assert_eq!(made, Drive::default());
}

#[test]
fn a_count_is_a_whole_number_from_one_to_the_most() -> Result<(), String> {
    assert_eq!(count("agents", 1, MOST_AGENTS), Ok(1));
    assert_eq!(count("agents", 16, MOST_AGENTS), Ok(16));
    for given in [0, -3, 17] {
        let refused = count("agents", given, MOST_AGENTS)
            .err()
            .ok_or("accepted a count out of range")?;
        assert_eq!(refused.code, Code::Argument);
        assert_eq!(
            refused.message,
            format!("--agents {given} is out of range: pass a whole number from 1 to 16")
        );
    }
    Ok(())
}

#[test]
fn a_command_splits_at_blanks_and_double_quotes_group() {
    assert_eq!(words("agent --fast  {file}"), ["agent", "--fast", "{file}"]);
    assert_eq!(
        words("agent --prompt \"Read {file} first\" \"\" x\ty"),
        ["agent", "--prompt", "Read {file} first", "", "x", "y"]
    );
    assert_eq!(words("a\"b c\"d"), ["ab cd"]);
    assert_eq!(words("   "), Vec::<String>::new());
    assert_eq!(words(""), Vec::<String>::new());
}

#[test]
fn an_agent_name_is_short_and_plain() -> Result<(), String> {
    for name in ["a", "b2", "review-bot", "x_1", &"n".repeat(MOST_NAME_CHARS)] {
        assert_eq!(agent_name(name), Ok(()), "{name}");
    }
    for name in ["", "a b", "all", "ä", &"n".repeat(MOST_NAME_CHARS + 1)] {
        let refused = agent_name(name).err().ok_or("accepted a bad name")?;
        assert_eq!(refused.code, Code::Argument, "{name}");
        assert!(refused.message.contains("cannot name an agent"), "{}", refused.message);
    }
    Ok(())
}

#[test]
fn an_agent_starts_only_where_a_command_says_how() -> Result<(), String> {
    let ready = Drive {
        command: "agent {file}".to_owned(),
        ..Drive::default()
    };
    assert_eq!(startable(&ready), Ok(()));
    for command in ["", "   "] {
        let blank = Drive {
            command: command.to_owned(),
            ..Drive::default()
        };
        let refused = startable(&blank).err().ok_or("started without a command")?;
        assert_eq!(refused.code, Code::Missing);
        assert!(
            refused.message.starts_with("no command starts an agent yet"),
            "{}",
            refused.message
        );
    }
    Ok(())
}

#[test]
fn the_view_of_the_drive_names_its_state_command_and_model() {
    let off = driven(&Drive::default(), 0);
    assert!(off.contains(OFF), "{off}");
    assert!(off.contains(NO_COMMAND), "{off}");
    assert!(off.contains(NO_MODEL), "{off}");
    assert!(!off.contains("SAID"), "{off}");
    let on = Drive {
        on: true,
        agents: 2,
        runs: 30,
        command: "agent {file}".to_owned(),
        model: "small".to_owned(),
        said: "paused after 30 runs".to_owned(),
        ..Drive::default()
    };
    let text = driven(&on, 4);
    assert!(
        text.contains("on: 2 agents at once, 4 of 30 runs spent since the start"),
        "{text}"
    );
    assert!(text.contains("agent {file}"), "{text}");
    assert!(text.contains("small"), "{text}");
    assert!(text.contains("SAID"), "{text}");
    assert!(text.contains("paused after 30 runs"), "{text}");
}

#[test]
fn a_name_to_act_under_is_a_plain_word_that_cannot_break_an_answer() {
    assert_eq!(caller("review-bot_2"), Ok(()));
    assert_eq!(caller(&"a".repeat(32)), Ok(()));
    for wrong in ["a\nTASK t-0001 fake", "../x", "two words", "", &"a".repeat(33)] {
        let refused = caller(wrong).err().map(|failure| (failure.code, failure.message));
        assert_eq!(
            refused,
            Some((
                Code::Argument,
                format!(
                    "{wrong:?} cannot name an agent: set HYPHA_AGENT to 1 to 32 letters, digits, - or _, like a, b2 \
                     or review-bot"
                )
            )),
            "{wrong:?}"
        );
    }
}

#[test]
fn a_command_is_one_line_whose_quotes_close_and_a_model_is_one_line() {
    let said = |outcome: Result<(), hypha_domain::answers::Failure>| {
        outcome.err().map(|failure| (failure.code, failure.message))
    };
    let line = "the command is one line: join its words with spaces, or put them in a script that it runs";
    for broken in [
        "agent {brief}\n--fast",
        "agent {brief}\r\n--fast",
        "agent\r{brief}",
        "agent\u{2028}{brief}",
        "agent\u{2029}{brief}",
        "agent\u{85}{brief}",
    ] {
        assert_eq!(
            said(fits(broken)),
            Some((Code::Argument, line.to_owned())),
            "{broken:?}"
        );
    }
    let open = "the command opens a quote it does not close: close it with \", or leave the quote out";
    for broken in ["agent \"{brief}", "\"", "agent \"a b\" \"c"] {
        assert_eq!(
            said(fits(broken)),
            Some((Code::Argument, open.to_owned())),
            "{broken:?}"
        );
    }
    for kept in ["agent \"{brief}\"", "agent \"\" {file}", "agent {brief}"] {
        assert_eq!(fits(kept), Ok(()), "{kept:?}");
    }
    for broken in ["fast\nslow", "fast\u{2028}slow", "fast\u{2029}slow"] {
        assert_eq!(
            said(one_line(MODEL, broken)),
            Some((
                Code::Argument,
                "--model is one line: write it as the command takes it".to_owned()
            )),
            "{broken:?}"
        );
    }
    assert_eq!(one_line(MODEL, "fast-2"), Ok(()));
}
