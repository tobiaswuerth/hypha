use std::error::Error;
use std::fs;
use std::path::{Path, PathBuf};

use hypha_app::{Arguments, CLI_LEASE_SECONDS, Call, DRIVE, INIT, Setting, adopt, perform, scheduler};
use hypha_domain::answers::{Code, Failure};
use hypha_domain::defaults::Defaults;
use hypha_domain::drive::{Drive, drive};
use hypha_store::{find, read};
use hypha_testkit::fresh;

const NOW: i64 = 100_000;

fn setting(name: &str, home: &Path) -> Result<Setting, Box<dyn Error>> {
    Ok(Setting {
        directory: fresh!(name)?,
        agent: None,
        role: None,
        lease: CLI_LEASE_SECONDS,
        run_end: None,
        home: home.to_path_buf(),
    })
}

fn init(setting: &Setting) -> Result<String, Failure> {
    perform(&INIT, &Call::new(setting.clone(), NOW, 1, Arguments::default()))
}

fn driven(setting: &Setting, arguments: Arguments) -> Result<String, Failure> {
    perform(&DRIVE, &Call::new(setting.clone(), NOW, 3, arguments))
}

fn stored(setting: &Setting) -> Result<Drive, Box<dyn Error>> {
    let site = find(&setting.directory)?;
    Ok(drive(&read(&site, |ledger| ledger.settings())?))
}

fn home(name: &str) -> Result<PathBuf, Box<dyn Error>> {
    Ok(fresh!(name)?)
}

fn mine() -> Arguments {
    Arguments::default()
        .with("command", "agent --print {brief}")
        .with("model", "fast")
        .with("agents", 3_i64)
        .with("runs", 40_i64)
        .with("check-seconds", 90_i64)
}

#[test]
fn a_project_saves_its_scheduler_setup_as_the_default_and_a_new_project_takes_it_up() -> Result<(), Box<dyn Error>> {
    let home = home("mine-home")?;
    let first = setting("mine-first", &home)?;
    init(&first)?;
    let said = driven(&first, mine().with("save-default", true))?;
    assert!(said.contains("kept as your default scheduler setup in "), "{said}");
    assert!(
        said.contains("command agent --print {brief}, model fast, 3 agents at once"),
        "{said}"
    );
    assert!(fs::read_to_string(home.join("drive.txt"))?.contains("\nagents = 3\n"));
    let found = scheduler(&home)?.ok_or("no default was found")?;
    assert_eq!(found.agents, Some(3));
    let second = setting("mine-second", &home)?;
    let made = init(&second)?;
    assert!(
        made.contains("took your default scheduler setup: command agent --print {brief}"),
        "{made}"
    );
    let taken = stored(&second)?;
    assert_eq!(
        (
            taken.command.as_str(),
            taken.model.as_str(),
            taken.agents,
            taken.runs,
            taken.check_seconds
        ),
        ("agent --print {brief}", "fast", 3, 40, 90)
    );
    Ok(())
}

#[test]
fn the_default_playbook_and_the_projects_own_settings_win_over_the_default() -> Result<(), Box<dyn Error>> {
    let home = home("mine-book-home")?;
    fs::create_dir_all(home.join("playbooks"))?;
    fs::write(home.join("playbooks").join("pair.txt"), "[drive]\nagents = 2\n")?;
    fs::write(home.join("playbooks").join("default"), "pair\n")?;
    fs::write(home.join("drive.txt"), "command = agent {file}\nagents = 5\nruns = 7\n")?;
    let fresh = setting("mine-book", &home)?;
    init(&fresh)?;
    let taken = stored(&fresh)?;
    assert_eq!(
        (taken.command.as_str(), taken.agents, taken.runs),
        ("agent {file}", 2, 7)
    );
    driven(&fresh, Arguments::default().with("runs", 9_i64))?;
    fs::write(home.join("drive.txt"), "command = other {file}\nruns = 3\n")?;
    assert_eq!(adopt(&fresh.directory, &home)?, "");
    assert_eq!(stored(&fresh)?.command, "agent {file}");
    Ok(())
}

#[test]
fn an_opened_project_without_a_command_takes_what_it_has_not_set() -> Result<(), Box<dyn Error>> {
    let bare = home("mine-open-bare")?;
    let opened = setting("mine-open", &bare)?;
    init(&opened)?;
    driven(&opened, Arguments::default().with("agents", 6_i64))?;
    assert_eq!(adopt(&opened.directory, &bare)?, "");
    let home = home("mine-open-home")?;
    fs::write(
        home.join("drive.txt"),
        "command = agent {file}\nagents = 2\nmodel = fast\n",
    )?;
    let said = adopt(&opened.directory, &home)?;
    assert_eq!(
        said,
        "took your default scheduler setup: command agent {file}, model fast"
    );
    let taken = stored(&opened)?;
    assert_eq!(
        (taken.command.as_str(), taken.model.as_str(), taken.agents),
        ("agent {file}", "fast", 6)
    );
    Ok(())
}

#[test]
fn use_default_writes_the_default_over_the_project_and_the_flags_of_the_same_call_win() -> Result<(), Box<dyn Error>> {
    let home = home("mine-use-home")?;
    let used = setting("mine-use", &home)?;
    init(&used)?;
    driven(&used, mine())?;
    fs::write(home.join("drive.txt"), "command = other {file}\nagents = 2\nruns = 8\n")?;
    let said = driven(
        &used,
        Arguments::default().with("use-default", true).with("runs", 12_i64),
    )?;
    assert!(
        said.contains("took your default scheduler setup: command other {file}"),
        "{said}"
    );
    assert!(said.contains("\nCOMMAND    other {file}\n"), "{said}");
    let taken = stored(&used)?;
    assert_eq!(
        (taken.command.as_str(), taken.model.as_str(), taken.agents, taken.runs),
        ("other {file}", "fast", 2, 12)
    );
    Ok(())
}

#[test]
fn a_missing_or_broken_default_and_a_missing_home_are_refused_with_the_fix() -> Result<(), Box<dyn Error>> {
    let home = home("mine-broken-home")?;
    let target = setting("mine-broken", &home)?;
    init(&target)?;
    let none = driven(&target, Arguments::default().with("use-default", true))
        .err()
        .ok_or("used a default that is not there")?;
    assert_eq!(none.code, Code::Missing);
    assert!(none.message.contains("hypha drive --save-default"), "{}", none.message);
    fs::write(home.join("drive.txt"), "agents = lots\n")?;
    let refused = driven(&target, Arguments::default().with("use-default", true))
        .err()
        .ok_or("used a broken default")?;
    assert_eq!(refused.code, Code::Argument);
    assert!(
        refused
            .message
            .contains("drive.txt line 1: agents = lots is not allowed"),
        "{}",
        refused.message
    );
    assert!(
        refused.message.contains("hypha drive --save-default"),
        "{}",
        refused.message
    );
    let homeless = setting("mine-homeless", Path::new(""))?;
    init(&homeless)?;
    let commanded = Arguments::default()
        .with("command", "agent {brief}")
        .with("save-default", true);
    let lost = driven(&homeless, commanded).err().ok_or("saved without a home")?;
    assert_eq!(lost.code, Code::Missing);
    assert_eq!(scheduler(Path::new(""))?, None::<Defaults>);
    Ok(())
}

#[test]
fn a_default_is_not_saved_from_a_project_without_a_command() -> Result<(), Box<dyn Error>> {
    let home = home("mine-bare-home")?;
    let bare = setting("mine-bare", &home)?;
    init(&bare)?;
    let refused = driven(&bare, Arguments::default().with("save-default", true))
        .err()
        .ok_or("saved a default without a command")?;
    assert_eq!(refused.code, Code::Argument);
    assert!(
        refused
            .message
            .contains("this project has no command to keep as your default"),
        "{}",
        refused.message
    );
    assert!(refused.message.contains("--command"), "{}", refused.message);
    assert!(!home.join("drive.txt").exists());
    Ok(())
}

#[test]
fn a_broken_default_never_stops_init_or_opening_and_says_how_to_fix_it() -> Result<(), Box<dyn Error>> {
    let home = home("mine-never-home")?;
    let broken = ["color = red\n", "agents 2\n", "runs = 2\nruns = 3\n", "agents = 0\n"];
    for (at, text) in broken.iter().enumerate() {
        fs::write(home.join("drive.txt"), text)?;
        let fresh = setting(&format!("mine-never-{at}"), &home)?;
        let made = init(&fresh)?;
        assert!(
            made.contains("your default scheduler setup was not taken: drive.txt line"),
            "{made}"
        );
        assert!(made.contains("fix or delete"), "{made}");
        assert_eq!(stored(&fresh)?.command, "");
        let opened = adopt(&fresh.directory, &home)?;
        assert!(
            opened.starts_with("your default scheduler setup was not taken"),
            "{opened}"
        );
    }
    let own = setting("mine-never-own", &home)?;
    init(&own)?;
    driven(&own, Arguments::default().with("command", "agent {brief}"))?;
    fs::write(home.join("drive.txt"), format!("agents = {}\n", "9".repeat(5_000)))?;
    assert_eq!(adopt(&own.directory, &home)?, "");
    let long = setting("mine-never-long", &home)?;
    let made = init(&long)?;
    assert!(made.len() < 2_000, "{}", made.len());
    assert!(made.contains('…'), "{made}");
    fs::write(home.join("drive.txt"), "\u{feff}agents = 2\ncommand = agent {file}\n")?;
    let bom = setting("mine-never-bom", &home)?;
    init(&bom)?;
    assert_eq!(stored(&bom)?.agents, 2);
    fs::write(home.join("drive.txt"), "# nothing set yet\n")?;
    let empty = setting("mine-never-empty", &home)?;
    let made = init(&empty)?;
    assert!(!made.contains("default scheduler setup"), "{made}");
    Ok(())
}

#[test]
fn a_command_longer_than_the_limit_is_refused_with_the_limit() -> Result<(), Box<dyn Error>> {
    let home = home("mine-long-home")?;
    let long = setting("mine-long", &home)?;
    init(&long)?;
    let command = format!("agent {{brief}} {}", "x".repeat(4_000));
    let refused = driven(&long, Arguments::default().with("command", command.as_str()))
        .err()
        .ok_or("took a command past the limit")?;
    assert_eq!(refused.code, Code::Argument);
    assert_eq!(
        refused.message,
        "the command is 4014 characters long: keep it to at most 4000, and put what does not fit in a script that it runs"
    );
    assert_eq!(stored(&long)?.command, "");
    Ok(())
}

#[test]
fn a_command_or_model_of_two_lines_or_an_open_quote_is_refused_and_nothing_is_stored() -> Result<(), Box<dyn Error>> {
    let home = home("mine-lines-home")?;
    let lines = setting("mine-lines", &home)?;
    init(&lines)?;
    let cases = [
        Arguments::default().with("command", "agent {brief}\n--fast"),
        Arguments::default().with("command", "agent \"{brief}"),
        Arguments::default().with("model", "fast\nslow"),
    ];
    for arguments in cases {
        let refused = driven(&lines, arguments)
            .err()
            .ok_or("took a broken command or model")?;
        assert_eq!(refused.code, Code::Argument, "{}", refused.message);
    }
    let kept = stored(&lines)?;
    assert_eq!((kept.command.as_str(), kept.model.as_str()), ("", ""));
    Ok(())
}
