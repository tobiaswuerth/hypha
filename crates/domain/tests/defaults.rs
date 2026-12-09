use std::error::Error;

use hypha_domain::answers::Code;
use hypha_domain::defaults::{Defaults, assignments, describe, kept, missing, parse, written};
use hypha_domain::drive::{AGENTS, CHECK_SECONDS, COMMAND, Drive, MODEL, RUNS, fits};

fn whole() -> Defaults {
    Defaults {
        command: Some("agent --print {brief}".to_owned()),
        model: Some("fast".to_owned()),
        agents: Some(3),
        runs: Some(40),
        check_seconds: Some(90),
    }
}

fn pairs(list: &[(&str, &str)]) -> Vec<(String, String)> {
    list.iter()
        .map(|(key, value)| ((*key).to_owned(), (*value).to_owned()))
        .collect()
}

#[test]
fn a_projects_drive_is_kept_whole_and_reads_back_the_same() -> Result<(), Box<dyn Error>> {
    let drive = Drive {
        command: "agent --print {brief}".to_owned(),
        model: "fast".to_owned(),
        agents: 3,
        runs: 40,
        check_seconds: 90,
        on: true,
        ..Drive::default()
    };
    let defaults = kept(&drive);
    assert_eq!(defaults, whole());
    let text = written(&defaults);
    assert!(text.starts_with("# "), "{text}");
    assert!(text.contains("\ncommand = agent --print {brief}\n"), "{text}");
    assert_eq!(parse(&text)?, defaults);
    Ok(())
}

#[test]
fn a_file_that_names_only_some_settings_sets_only_those() -> Result<(), Box<dyn Error>> {
    let read = parse("# mine\n\n  agents = 2  \nmodel =\n")?;
    assert_eq!(
        read,
        Defaults {
            agents: Some(2),
            model: Some(String::new()),
            ..Defaults::default()
        }
    );
    assert_eq!(
        assignments(&read),
        vec![(MODEL, String::new()), (AGENTS, "2".to_owned())]
    );
    assert!(
        written(&read).ends_with("\nmodel =\nagents = 2\n"),
        "{}",
        written(&read)
    );
    assert_eq!(parse("")?, Defaults::default());
    assert_eq!(
        parse("\u{feff}agents = 2\n")?,
        Defaults {
            agents: Some(2),
            ..Defaults::default()
        }
    );
    Ok(())
}

#[test]
fn a_long_value_is_cut_in_the_message_and_a_long_command_is_refused_with_the_limit() -> Result<(), Box<dyn Error>> {
    let digits = "9".repeat(5_000);
    let failure = parse(&format!("agents = {digits}\n")).err().ok_or("took 5000 digits")?;
    assert!(failure.message.len() < 300, "{}", failure.message);
    assert!(failure.message.contains("agents = 9999999999"), "{}", failure.message);
    assert!(failure.message.contains('…'), "{}", failure.message);
    let line = parse(&format!("{digits}\n")).err().ok_or("took a line of digits")?;
    assert!(line.message.len() < 300, "{}", line.message);
    let key = parse(&format!("{digits} = 1\n")).err().ok_or("took a key of digits")?;
    assert!(key.message.len() < 300, "{}", key.message);
    let command = format!("command = agent {{brief}} {}\n", "x".repeat(4_000));
    let long = parse(&command).err().ok_or("took a long command")?;
    assert_eq!(
        long.message,
        "drive.txt line 1: the command is 4014 characters long: keep it to at most 4000, and put what does not fit in a \
         script that it runs: fix the command"
    );
    assert_eq!(fits(&"x".repeat(4_000)), Ok(()));
    Ok(())
}

#[test]
fn a_line_the_file_cannot_hold_is_refused_with_its_number_and_the_fix() -> Result<(), Box<dyn Error>> {
    let cases = [
        (
            "agents 2\n",
            "line 1: \"agents 2\" sets nothing: write key = value, like agents = 2",
        ),
        (
            "color = red\n",
            "line 1: \"color\" is no setting: use command, model, agents, runs or check_seconds",
        ),
        (
            "runs = 2\nruns = 3\n",
            "line 2: runs is there twice: remove one of them",
        ),
        (
            "agents = 99\n",
            "line 1: agents = 99 is not allowed: write a whole number from 1 to 16",
        ),
        (
            "check_seconds = soon\n",
            "line 1: check_seconds = soon is not allowed: write a whole number from 1 to 3600",
        ),
        (
            "runs = 0\n",
            "line 1: runs = 0 is not allowed: write a whole number from 1 to 10000",
        ),
        (
            "command = agent --print\n",
            "line 1: the command has no place for the brief",
        ),
    ];
    for (text, said) in cases {
        let failure = parse(text).err().ok_or("the file was accepted")?;
        assert_eq!(failure.code, Code::Argument, "{text}");
        assert!(failure.message.contains(said), "{text}: {}", failure.message);
        assert!(failure.message.starts_with("drive.txt "), "{}", failure.message);
    }
    Ok(())
}

#[test]
fn a_project_without_a_command_takes_the_settings_it_has_not_set_and_one_with_a_command_takes_none() {
    let defaults = whole();
    let bare = missing(&defaults, &pairs(&[(AGENTS, "5"), (COMMAND, " ")]));
    assert_eq!(
        bare,
        Defaults {
            agents: None,
            ..whole()
        }
    );
    let modelled = missing(&defaults, &pairs(&[(MODEL, "big"), (RUNS, "2"), (CHECK_SECONDS, "5")]));
    assert_eq!(
        modelled,
        Defaults {
            command: whole().command,
            agents: Some(3),
            ..Defaults::default()
        }
    );
    assert_eq!(
        missing(&defaults, &pairs(&[(COMMAND, "mine {file}")])),
        Defaults::default()
    );
    assert_eq!(missing(&Defaults::default(), &pairs(&[])), Defaults::default());
}

#[test]
fn the_defaults_are_described_in_one_line() {
    assert_eq!(
        describe(&whole()),
        "command agent --print {brief}, model fast, 3 agents at once, 40 runs per start, checks of 90 s"
    );
    let one = Defaults {
        agents: Some(1),
        model: Some(String::new()),
        ..Defaults::default()
    };
    assert_eq!(describe(&one), "no model, 1 agent at once");
    assert_eq!(describe(&Defaults::default()), "nothing");
}
