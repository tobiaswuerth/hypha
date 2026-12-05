use std::error::Error;
use std::path::PathBuf;

use hypha_app::{Arguments, CLI_LEASE_SECONDS, Call, INIT, POLICY, Setting, perform, snapshot};
use hypha_domain::answers::Code;
use hypha_domain::policy::{Key, RETIRED, USUAL, policy};
use hypha_domain::render::policy::listed;
use hypha_store::{find, read, write};
use hypha_testkit::fresh;

const NOW: i64 = 100_000;

fn project(name: &str) -> Result<Setting, Box<dyn Error>> {
    let setting = Setting {
        directory: fresh!(name)?,
        agent: None,
        role: None,
        lease: CLI_LEASE_SECONDS,
        run_end: None,
        home: PathBuf::new(),
    };
    perform(&INIT, &Call::new(setting.clone(), NOW, 1, Arguments::default()))?;
    Ok(setting)
}

fn run(setting: &Setting, arguments: Arguments) -> Result<String, hypha_domain::answers::Failure> {
    perform(&POLICY, &Call::new(setting.clone(), NOW, 3, arguments))
}

fn stored(setting: &Setting) -> Result<Vec<(String, String)>, Box<dyn Error>> {
    let site = find(&setting.directory)?;
    Ok(read(&site, |ledger| ledger.settings())?)
}

fn set(items: &[&str]) -> Arguments {
    Arguments::default().with(
        "set",
        items.iter().map(|item| (*item).to_owned()).collect::<Vec<String>>(),
    )
}

fn reset(items: &[&str]) -> Arguments {
    Arguments::default().with(
        "reset",
        items.iter().map(|item| (*item).to_owned()).collect::<Vec<String>>(),
    )
}

#[test]
fn a_fresh_project_shows_every_limit_at_its_default_and_stores_nothing() -> Result<(), Box<dyn Error>> {
    let setting = project("policy-fresh")?;
    let shown = run(&setting, Arguments::default())?;
    assert_eq!(shown, listed(&USUAL));
    assert!(
        shown.starts_with("POLICY     reviews 2 count · default 2 · 0 to 10 · "),
        "{shown}"
    );
    assert_eq!(stored(&setting)?, []);
    Ok(())
}

#[test]
fn a_set_keeps_only_the_limits_that_differ_from_their_default() -> Result<(), Box<dyn Error>> {
    let setting = project("policy-set")?;
    let shown = run(&setting, set(&["reviews=3", "tidy_at=7", "tasks=3"]))?;
    let wanted = USUAL.with(Key::Reviews, 3).with(Key::TidyAt, 7);
    assert_eq!(shown, listed(&wanted));
    assert_eq!(
        stored(&setting)?,
        [
            ("policy.reviews".to_owned(), "3".to_owned()),
            ("policy.tidy_at".to_owned(), "7".to_owned()),
        ]
    );
    let site = find(&setting.directory)?;
    assert_eq!(read(&site, |ledger| Ok(policy(&ledger.settings()?)))?, wanted);
    let back = run(&setting, set(&["reviews=2"]))?;
    assert_eq!(back, listed(&USUAL.with(Key::TidyAt, 7)));
    assert_eq!(stored(&setting)?, [("policy.tidy_at".to_owned(), "7".to_owned())]);
    Ok(())
}

#[test]
fn a_reset_returns_a_limit_to_its_default_and_leaves_the_others() -> Result<(), Box<dyn Error>> {
    let setting = project("policy-reset")?;
    run(&setting, set(&["reviews=3", "silent=5", "plan_seconds=900"]))?;
    let shown = run(&setting, reset(&["reviews", "tasks"]))?;
    assert_eq!(shown, listed(&USUAL.with(Key::Silent, 5).with(Key::PlanSeconds, 900)));
    assert_eq!(
        stored(&setting)?,
        [
            ("policy.plan_seconds".to_owned(), "900".to_owned()),
            ("policy.silent".to_owned(), "5".to_owned()),
        ]
    );
    Ok(())
}

#[test]
fn a_call_with_a_bad_item_changes_nothing_and_names_the_fix() -> Result<(), Box<dyn Error>> {
    let setting = project("policy-refused")?;
    run(&setting, set(&["silent=5"]))?;
    let refusals = [
        (
            set(&["reviews=3", "tasks=99"]),
            "tasks=99 is not allowed: write a whole number from 1 to 10 (count)",
        ),
        (
            set(&["reviews"]),
            "\"reviews\" sets no key: write key=value, like reviews=3",
        ),
        (
            reset(&["reviewz"]),
            "no policy key \"reviewz\": use one of reviews, decisions, ",
        ),
        (
            set(&["reviews=3"]).with("reset", vec!["reviews".to_owned()]),
            "--set and --reset both name reviews: pass it to one of them",
        ),
    ];
    for (arguments, message) in refusals {
        let failure = run(&setting, arguments).err().ok_or("the call was accepted")?;
        assert_eq!(failure.code, Code::Argument);
        assert!(failure.message.starts_with(message), "{}", failure.message);
        assert_eq!(stored(&setting)?, [("policy.silent".to_owned(), "5".to_owned())]);
    }
    Ok(())
}

#[test]
fn the_verb_works_from_a_folder_below_the_project() -> Result<(), Box<dyn Error>> {
    let setting = project("policy-below")?;
    let below = setting.directory.join("src");
    std::fs::create_dir_all(&below)?;
    let from_below = Setting {
        directory: below,
        agent: None,
        role: None,
        lease: CLI_LEASE_SECONDS,
        run_end: None,
        home: PathBuf::new(),
    };
    assert_eq!(run(&from_below, Arguments::default())?, listed(&USUAL));
    Ok(())
}

#[test]
fn the_snapshot_of_the_view_carries_the_policy_of_the_project() -> Result<(), Box<dyn Error>> {
    let setting = project("policy-view")?;
    assert_eq!(snapshot(&setting.directory, NOW)?.policy, USUAL);
    run(&setting, set(&["reviews=3", "plan_seconds=900"]))?;
    let wanted = USUAL.with(Key::Reviews, 3).with(Key::PlanSeconds, 900);
    assert_eq!(snapshot(&setting.directory, NOW)?.policy, wanted);
    Ok(())
}

#[test]
fn a_stored_limit_that_was_taken_out_is_ignored_and_dropped_the_next_time_the_policy_is_written()
-> Result<(), Box<dyn Error>> {
    for name in RETIRED {
        let setting = project(&format!("policy-retired-{name}"))?;
        let key = format!("policy.{name}");
        let site = find(&setting.directory)?;
        write(&site, |ledger| ledger.set(&key, "7"))?;
        assert_eq!(policy(&read(&site, |ledger| ledger.settings())?), USUAL);
        assert_eq!(run(&setting, Arguments::default())?, listed(&USUAL));
        assert_eq!(
            stored(&setting)?,
            [(key.clone(), "7".to_owned())],
            "reading drops nothing"
        );
        run(&setting, set(&["reviews=3"]))?;
        assert_eq!(stored(&setting)?, [("policy.reviews".to_owned(), "3".to_owned())]);
        write(&site, |ledger| ledger.set(&key, "7"))?;
        run(&setting, reset(&["reviews"]))?;
        assert_eq!(stored(&setting)?, []);
    }
    Ok(())
}
