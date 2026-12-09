use std::error::Error;
use std::fs;
use std::path::{Path, PathBuf};

use hypha_app::{
    Arguments, CLI_LEASE_SECONDS, Call, DRIVE, Edit, INIT, PLAYBOOK, POLICY, Setting, keep, perform, roles,
};
use hypha_domain::answers::{Code, Failure};
use hypha_domain::drive::drive;
use hypha_domain::playbook::{describe, parse};
use hypha_domain::policy::{Key, policy};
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

fn project(name: &str, home: &Path) -> Result<Setting, Box<dyn Error>> {
    let made = setting(name, home)?;
    init(&made)?;
    Ok(made)
}

fn run(setting: &Setting, arguments: Arguments) -> Result<String, Failure> {
    perform(&PLAYBOOK, &Call::new(setting.clone(), NOW, 3, arguments))
}

fn named(verb: &str, name: &str) -> Arguments {
    Arguments::default().with(verb, name)
}

fn stored(setting: &Setting) -> Result<Vec<(String, String)>, Box<dyn Error>> {
    let site = find(&setting.directory)?;
    Ok(read(&site, |ledger| ledger.settings())?)
}

fn tuned(setting: &Setting) -> Result<(), Box<dyn Error>> {
    let limits = Arguments::default().with("set", vec!["reviews=4".to_owned(), "tasks=7".to_owned()]);
    perform(&POLICY, &Call::new(setting.clone(), NOW, 3, limits))?;
    let driving = Arguments::default()
        .with("agents", 3_i64)
        .with("runs", 11_i64)
        .with("check-seconds", 45_i64)
        .with("model", "small")
        .with("command", "agent {brief}");
    perform(&DRIVE, &Call::new(setting.clone(), NOW, 3, driving))?;
    let edit = Edit {
        name: "work".to_owned(),
        model: "big".to_owned(),
        arguments: String::new(),
        actions: "show, find, conclude".to_owned(),
        minutes: "9".to_owned(),
        prompt: "Do the one task.\n\nThen stop.".to_owned(),
    };
    keep(&setting.directory, &edit)?;
    Ok(())
}

fn homes(name: &str) -> Result<PathBuf, Box<dyn Error>> {
    Ok(fresh!(name)?)
}

#[test]
fn a_project_saves_its_setup_and_another_takes_it_up_with_the_same_policy_drive_and_roles() -> Result<(), Box<dyn Error>>
{
    let home = homes("book-home")?;
    let first = project("book-first", &home)?;
    tuned(&first)?;
    let saved = run(&first, named("export", "fast"))?;
    let text = fs::read_to_string(home.join("playbooks").join("fast.txt"))?;
    let book = parse("fast", &text)?;
    assert_eq!(
        saved,
        format!("saved this project's setup as playbook fast: {}\n", describe(&book))
    );
    assert!(text.contains("reviews = 4\n") && text.contains("tasks = 7\n"), "{text}");
    assert!(
        text.contains("agents = 3\nruns = 11\ncheck_seconds = 45\nmodel = small\n"),
        "{text}"
    );
    assert!(!text.contains("agent {brief}"), "{text}");
    assert!(text.contains("[role work]\n  model: big\n"), "{text}");
    assert_eq!(book.roles.len(), 1);

    let second = project("book-second", &home)?;
    let applied = run(&second, named("apply", "fast"))?;
    assert_eq!(applied, format!("applied playbook fast: {}\n", describe(&book)));
    let (before, after) = (stored(&first)?, stored(&second)?);
    assert_eq!(policy(&before), policy(&after));
    let (kept, taken) = (drive(&before), drive(&after));
    assert_eq!(
        (taken.agents, taken.runs, taken.check_seconds, taken.model.as_str()),
        (3, 11, 45, "small")
    );
    assert_eq!(kept.command, "agent {brief}");
    assert_eq!(taken.command, "");
    assert!(!taken.on);
    assert_eq!(roles(&first.directory)?, roles(&second.directory)?);
    assert_eq!(policy(&after).get(Key::Reviews), 4);
    Ok(())
}

#[test]
fn an_applied_playbook_changes_only_what_it_lists() -> Result<(), Box<dyn Error>> {
    let home = homes("book-partial-home")?;
    let target = project("book-partial", &home)?;
    tuned(&target)?;
    let playbooks = home.join("playbooks");
    fs::create_dir_all(&playbooks)?;
    fs::write(
        playbooks.join("small.txt"),
        "[policy]\nreviews = 1\n\n[drive]\nruns = 5\n",
    )?;
    run(&target, named("apply", "small"))?;
    let after = stored(&target)?;
    assert_eq!(policy(&after).get(Key::Reviews), 1);
    assert_eq!(policy(&after).get(Key::Tasks), 7);
    let driving = drive(&after);
    assert_eq!((driving.agents, driving.runs, driving.model.as_str()), (3, 5, "small"));
    assert_eq!(driving.command, "agent {brief}");
    assert_eq!(roles(&target.directory)?.iter().filter(|role| role.edited).count(), 1);
    fs::write(playbooks.join("usual.txt"), "[policy]\nreviews = 2\n")?;
    run(&target, named("apply", "usual"))?;
    assert!(!stored(&target)?.iter().any(|(name, _)| name == "policy.reviews"));
    Ok(())
}

#[test]
fn a_playbook_is_not_overwritten_unless_replace_says_so() -> Result<(), Box<dyn Error>> {
    let home = homes("book-replace-home")?;
    let target = project("book-replace", &home)?;
    run(&target, named("export", "mine"))?;
    let refused = run(&target, named("export", "mine"))
        .err()
        .ok_or("overwrote a playbook")?;
    assert_eq!(
        (refused.code, refused.message),
        (
            Code::Exists,
            "playbook mine exists already: pass --replace to overwrite it, or use another name".to_owned()
        )
    );
    tuned(&target)?;
    run(&target, named("export", "mine").with("replace", true))?;
    let text = fs::read_to_string(home.join("playbooks").join("mine.txt"))?;
    assert!(text.contains("reviews = 4\n"), "{text}");
    Ok(())
}

#[test]
fn the_list_shows_the_playbooks_and_which_is_the_default() -> Result<(), Box<dyn Error>> {
    let home = homes("book-list-home")?;
    let target = project("book-list", &home)?;
    let none = run(&target, Arguments::default())?;
    assert!(
        none.starts_with("PLAYBOOKS  none yet: hypha playbook --export <name>"),
        "{none}"
    );
    run(&target, named("export", "fast"))?;
    run(&target, named("export", "slow"))?;
    fs::write(home.join("playbooks").join("odd.txt"), "[policy]\nreviews = 99\n")?;
    let said = run(&target, named("default", "slow"))?;
    assert_eq!(
        said,
        "playbook slow is now the default: hypha init applies it to a new project\n"
    );
    let listed = run(&target, Arguments::default())?;
    assert!(
        listed.starts_with("PLAYBOOKS  fast · 6 limits, drive agents = 1"),
        "{listed}"
    );
    assert!(
        listed.contains("\n           odd · broken: playbook odd line 2: reviews=99 is not allowed"),
        "{listed}"
    );
    assert!(listed.contains("\n           slow (default) · 6 limits"), "{listed}");
    assert!(
        listed.contains("\nCHANGE     hypha playbook --export <name>"),
        "{listed}"
    );
    Ok(())
}

#[test]
fn a_new_project_takes_up_the_default_playbook_and_says_so() -> Result<(), Box<dyn Error>> {
    let home = homes("book-init-home")?;
    let first = project("book-init-first", &home)?;
    tuned(&first)?;
    run(&first, named("export", "fast"))?;
    run(&first, named("default", "fast"))?;
    let book = parse("fast", &fs::read_to_string(home.join("playbooks").join("fast.txt"))?)?;
    let fresh = setting("book-init-second", &home)?;
    let said = init(&fresh)?;
    assert!(
        said.contains(&format!("\napplied the default playbook fast: {}\n", describe(&book))),
        "{said}"
    );
    assert_eq!(policy(&stored(&fresh)?).get(Key::Reviews), 4);
    assert_eq!(roles(&fresh.directory)?, roles(&first.directory)?);
    let plain = project("book-init-third", &homes("book-init-empty")?)?;
    assert_eq!(policy(&stored(&plain)?).get(Key::Reviews), 2);
    Ok(())
}

#[test]
fn a_default_playbook_that_is_missing_or_broken_lets_init_take_the_project_and_says_the_fix()
-> Result<(), Box<dyn Error>> {
    let home = homes("book-bad-home")?;
    let first = project("book-bad-first", &home)?;
    run(&first, named("export", "fast"))?;
    run(&first, named("default", "fast"))?;
    let playbooks = home.join("playbooks");
    fs::write(playbooks.join("fast.txt"), "[policy]\nreviews = 99\n")?;
    let broken = setting("book-bad-second", &home)?;
    let said = init(&broken)?;
    assert!(
        said.contains(
            "\nthe default playbook fast was not applied: playbook fast line 2: reviews=99 is not allowed: write a \
             whole number from 0 to 10 (count): fix it, then run hypha playbook --apply fast\n"
        ),
        "{said}"
    );
    assert_eq!(policy(&stored(&broken)?).get(Key::Reviews), 2);
    fs::write(playbooks.join("fast.txt"), "[policy]\nreviews = 5\n")?;
    run(&broken, named("apply", "fast"))?;
    assert_eq!(policy(&stored(&broken)?).get(Key::Reviews), 5);
    fs::write(
        playbooks.join("fast.txt"),
        "[policy]\nreviews = 7\n\n[role work]\n  actions: show, fly\n  ---\n  Go.\n",
    )?;
    let wrong = setting("book-bad-role", &home)?;
    let said = init(&wrong)?;
    assert!(
        said.contains("\nthe default playbook fast was not applied: fly is no action of an agent: "),
        "{said}"
    );
    assert_eq!(policy(&stored(&wrong)?).get(Key::Reviews), 2);
    assert_eq!(roles(&wrong.directory)?.iter().filter(|role| role.edited).count(), 0);
    fs::remove_file(playbooks.join("fast.txt"))?;
    let missing = setting("book-bad-third", &home)?;
    let said = init(&missing)?;
    assert!(
        said.contains(
            "\nthe default playbook fast was not applied: no playbook fast: hypha playbook lists the playbooks, hypha \
             playbook --export fast saves one: fix it, then run hypha playbook --apply fast\n"
        ),
        "{said}"
    );
    fs::write(playbooks.join("default"), [0xff_u8, 0xfe])?;
    let unread = setting("book-bad-fourth", &home)?;
    let said = init(&unread)?;
    assert!(said.contains("\nthe default playbook was not applied: "), "{said}");
    assert!(
        said.contains(": set it with hypha playbook --default <name>\n"),
        "{said}"
    );
    assert!(find(&unread.directory).is_ok());
    Ok(())
}

#[test]
fn a_playbook_that_cannot_be_applied_writes_nothing() -> Result<(), Box<dyn Error>> {
    let home = homes("book-refused-home")?;
    let target = project("book-refused", &home)?;
    let playbooks = home.join("playbooks");
    fs::create_dir_all(&playbooks)?;
    let wrong = "[policy]\nreviews = 7\n\n[drive]\nruns = 8\n\n[role work]\n  actions: show, fly\n  ---\n  Go.\n";
    fs::write(playbooks.join("wrong.txt"), wrong)?;
    let failure = run(&target, named("apply", "wrong"))
        .err()
        .ok_or("applied a wrong role")?;
    assert_eq!(
        (failure.code, failure.message),
        (
            Code::Argument,
            "fly is no action of an agent: use some of orient, next, show, find, add, update, checkpoint, conclude, \
             review"
                .to_owned()
        )
    );
    assert_eq!(stored(&target)?, []);
    assert_eq!(roles(&target.directory)?.iter().filter(|role| role.edited).count(), 0);
    Ok(())
}

#[test]
fn the_verb_refuses_what_it_cannot_do_and_says_the_fix() -> Result<(), Box<dyn Error>> {
    let home = homes("book-misuse-home")?;
    let target = project("book-misuse", &home)?;
    let cases = [
        (
            named("export", "a").with("apply", "b"),
            Code::Argument,
            "--export, --apply and --default exclude each other: pass one of them",
        ),
        (
            named("apply", "a").with("default", "a"),
            Code::Argument,
            "--export, --apply and --default exclude each other: pass one of them",
        ),
        (
            Arguments::default().with("replace", true),
            Code::Argument,
            "--replace goes with --export: pass --export <name> too, or drop --replace",
        ),
        (
            named("apply", "gone"),
            Code::Missing,
            "no playbook gone: hypha playbook lists the playbooks, hypha playbook --export gone saves one",
        ),
        (
            named("default", "gone"),
            Code::Missing,
            "no playbook gone: hypha playbook lists the playbooks, hypha playbook --export gone saves one",
        ),
        (
            named("export", "../up"),
            Code::Argument,
            "\"../up\" cannot name a playbook: use 1 to 32 letters, digits, - or _",
        ),
        (
            named("apply", "a b"),
            Code::Argument,
            "\"a b\" cannot name a playbook: use 1 to 32 letters, digits, - or _",
        ),
    ];
    for (arguments, code, message) in cases {
        let failure = run(&target, arguments).err().ok_or("the verb took a misuse")?;
        assert_eq!((failure.code, failure.message.as_str()), (code, message));
    }
    Ok(())
}

#[test]
fn without_a_home_folder_nothing_is_listed_and_nothing_is_kept() -> Result<(), Box<dyn Error>> {
    let target = project("book-nohome", Path::new(""))?;
    let listed = run(&target, Arguments::default())?;
    assert!(listed.starts_with("PLAYBOOKS  none yet"), "{listed}");
    let failure = run(&target, named("export", "a")).err().ok_or("kept a playbook")?;
    assert_eq!(
        (failure.code, failure.message),
        (
            Code::Missing,
            "no home folder keeps playbooks: set HYPHA_HOME to a folder".to_owned()
        )
    );
    Ok(())
}

#[test]
fn a_role_of_a_run_cannot_call_the_verb() -> Result<(), Box<dyn Error>> {
    let home = homes("book-barred-home")?;
    let target = project("book-barred", &home)?;
    let within = Setting {
        agent: Some("a".to_owned()),
        role: Some("work".to_owned()),
        ..target
    };
    let failure = run(&within, Arguments::default())
        .err()
        .ok_or("a run called playbook")?;
    assert_eq!(failure.code, Code::Refused);
    Ok(())
}

#[test]
fn a_playbook_that_lists_a_limit_taken_out_applies_the_rest_says_what_it_ignored_and_drops_the_stored_value()
-> Result<(), Box<dyn Error>> {
    let home = homes("book-retired-home")?;
    let target = project("book-retired", &home)?;
    let site = find(&target.directory)?;
    hypha_store::write(&site, |ledger| ledger.set("policy.obstacles", "5"))?;
    let playbooks = home.join("playbooks");
    fs::create_dir_all(&playbooks)?;
    fs::write(playbooks.join("old.txt"), "[policy]\nobstacles = 3\nreviews = 1\n")?;
    let said = run(&target, named("apply", "old"))?;
    assert!(
        said.contains("ignored obstacles, which Hypha does not have any more"),
        "{said}"
    );
    assert_eq!(stored(&target)?, [("policy.reviews".to_owned(), "1".to_owned())]);
    let listed = run(&target, Arguments::default())?;
    assert!(listed.contains("old \u{b7} 1 limits, ignored obstacles"), "{listed}");
    Ok(())
}
