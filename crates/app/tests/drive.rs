use std::error::Error;

use hypha_app::{Arguments, CLI_LEASE_SECONDS, Call, DRIVE, INIT, Setting, perform};
use hypha_domain::answers::Code;
use hypha_domain::drive::{SAID, SAID_AT};
use hypha_domain::planning::PLAN;
use hypha_domain::values::{Job, Lease};
use hypha_store::{find, read, write};
use hypha_testkit::fresh;

const NOW: i64 = 100_000;

fn project(name: &str) -> Result<Setting, Box<dyn Error>> {
    let setting = Setting {
        directory: fresh!(name)?,
        agent: None,
        role: None,
        lease: CLI_LEASE_SECONDS,
    };
    perform(&INIT, &Call::new(setting.clone(), NOW, 1, Arguments::default()))?;
    Ok(setting)
}

fn drive(setting: &Setting, now: i64, arguments: Arguments) -> Result<String, hypha_domain::answers::Failure> {
    perform(&DRIVE, &Call::new(setting.clone(), now, 3, arguments))
}

fn refused(setting: &Setting, arguments: Arguments) -> Result<(Code, String), Box<dyn Error>> {
    let failure = drive(setting, NOW, arguments).err().ok_or("drive was accepted")?;
    Ok((failure.code, failure.message))
}

fn lease(setting: &Setting) -> Result<Option<Lease>, Box<dyn Error>> {
    let site = find(&setting.directory)?;
    Ok(read(&site, |ledger| ledger.lease(PLAN))?)
}

#[test]
fn drive_without_arguments_shows_a_project_that_is_off_and_has_no_command_yet() -> Result<(), Box<dyn Error>> {
    let setting = project("drive-fresh")?;
    let answer = drive(&setting, NOW, Arguments::default())?;
    assert!(
        answer.starts_with("DRIVE      off: hypha drive --start lets hypha serve start agents"),
        "{answer}"
    );
    assert!(answer.contains("\nCOMMAND    none yet: pass --command "), "{answer}");
    assert!(
        answer.contains("\nMODEL      none: a role names its own, or the command needs none\n"),
        "{answer}"
    );
    assert!(!answer.contains("SAID"), "{answer}");
    Ok(())
}

#[test]
fn the_settings_are_kept_in_the_store_and_a_start_turns_the_scheduler_on_with_a_fresh_count()
-> Result<(), Box<dyn Error>> {
    let setting = project("drive-sets")?;
    let given = Arguments::default()
        .with("agents", 2_i64)
        .with("runs", 5_i64)
        .with("command", "  agent --prompt {brief}  ")
        .with("model", " small ")
        .with("check-seconds", 300_i64);
    let answer = drive(&setting, NOW, given)?;
    assert!(answer.contains("off: hypha drive --start"), "{answer}");
    assert!(answer.contains("\nCOMMAND    agent --prompt {brief}\n"), "{answer}");
    assert!(answer.contains("\nMODEL      small\n"), "{answer}");
    let started = drive(&setting, NOW + 7, Arguments::default().with("start", true))?;
    assert!(
        started.starts_with("DRIVE      on: 2 agents at once, 0 of 5 runs spent since the start\n"),
        "{started}"
    );
    let site = find(&setting.directory)?;
    let settings = read(&site, |ledger| ledger.settings())?;
    let kept: Vec<(&str, &str)> = settings
        .iter()
        .map(|(name, value)| (name.as_str(), value.as_str()))
        .collect();
    assert_eq!(
        kept,
        [
            ("agents", "2"),
            ("check_seconds", "300"),
            ("command", "agent --prompt {brief}"),
            ("model", "small"),
            ("on", "1"),
            ("runs", "5"),
            ("since", &(NOW + 7).to_string()),
        ]
    );
    Ok(())
}

#[test]
fn a_pause_turns_the_scheduler_off_again_and_both_at_once_is_refused() -> Result<(), Box<dyn Error>> {
    let setting = project("drive-pauses")?;
    drive(
        &setting,
        NOW,
        Arguments::default()
            .with("command", "agent {brief}")
            .with("start", true),
    )?;
    let paused = drive(&setting, NOW + 1, Arguments::default().with("pause", true))?;
    assert!(paused.starts_with("DRIVE      off: "), "{paused}");
    let both = Arguments::default().with("start", true).with("pause", true);
    assert_eq!(
        refused(&setting, both)?,
        (
            Code::Argument,
            "--start and --pause exclude each other: pass one of them".to_owned()
        )
    );
    Ok(())
}

#[test]
fn a_start_needs_a_command_that_every_role_can_fill() -> Result<(), Box<dyn Error>> {
    let setting = project("drive-unfilled")?;
    let (code, message) = refused(&setting, Arguments::default().with("start", true))?;
    assert_eq!(code, Code::Missing);
    assert!(message.starts_with("no command starts an agent yet: "), "{message}");
    let modelled = Arguments::default()
        .with("command", "agent --model {model} {brief}")
        .with("start", true);
    let (code, message) = refused(&setting, modelled.clone())?;
    assert_eq!(code, Code::Missing);
    assert!(message.starts_with("role plan: the command names {model}"), "{message}");
    let fine = modelled.with("model", "small");
    assert!(drive(&setting, NOW, fine)?.contains("on: 1 agent at once"));
    Ok(())
}

#[test]
fn a_command_without_a_place_for_the_brief_and_counts_out_of_range_are_refused() -> Result<(), Box<dyn Error>> {
    let setting = project("drive-refused")?;
    let (code, message) = refused(&setting, Arguments::default().with("command", "agent"))?;
    assert_eq!(code, Code::Argument);
    assert!(
        message.starts_with("the command has no place for the brief: "),
        "{message}"
    );
    let ranges = [
        ("agents", 0_i64),
        ("agents", 17),
        ("runs", 0),
        ("runs", 10_001),
        ("check-seconds", 0),
        ("check-seconds", 3_601),
    ];
    for (name, value) in ranges {
        let (code, message) = refused(&setting, Arguments::default().with(name, value))?;
        assert_eq!(code, Code::Argument, "--{name} {value}");
        assert!(
            message.starts_with(&format!("--{name} {value} is out of range: ")),
            "{message}"
        );
    }
    let site = find(&setting.directory)?;
    assert_eq!(read(&site, |ledger| ledger.settings())?, []);
    Ok(())
}

#[test]
fn a_start_drops_a_lapsed_planning_lease_and_keeps_a_live_one() -> Result<(), Box<dyn Error>> {
    let setting = project("drive-lease")?;
    let site = find(&setting.directory)?;
    let held = |until: i64| Lease {
        name: PLAN.to_owned(),
        owner: "b".to_owned(),
        until,
        seq: 0,
    };
    write(&site, |ledger| ledger.take_lease(&held(NOW + 600), NOW))?;
    let start = Arguments::default()
        .with("command", "agent {brief}")
        .with("start", true);
    drive(&setting, NOW, start.clone())?;
    assert_eq!(lease(&setting)?, Some(held(NOW + 600)));
    drive(&setting, NOW + 600, start)?;
    assert_eq!(lease(&setting)?, None);
    Ok(())
}

#[test]
fn the_answer_counts_the_runs_since_the_start_and_repeats_what_the_scheduler_said() -> Result<(), Box<dyn Error>> {
    let setting = project("drive-spent")?;
    drive(
        &setting,
        NOW,
        Arguments::default()
            .with("command", "agent {brief}")
            .with("start", true),
    )?;
    let site = find(&setting.directory)?;
    let job = |started_at: i64| Job {
        n: 0,
        name: "a1".to_owned(),
        profile: "work".to_owned(),
        node: "t-0001".to_owned(),
        started_at,
        ended_at: 0,
        ending: String::new(),
        result: String::new(),
    };
    write(&site, |ledger| {
        ledger.start_job(&job(NOW - 5))?;
        ledger.start_job(&job(NOW + 1))?;
        ledger.set(SAID, "started a2")?;
        ledger.set(SAID_AT, &NOW.to_string())
    })?;
    let answer = drive(&setting, NOW + 2, Arguments::default())?;
    assert!(
        answer.contains("on: 1 agent at once, 1 of 30 runs spent since the start"),
        "{answer}"
    );
    assert!(answer.ends_with("SAID       started a2\n"), "{answer}");
    Ok(())
}
