use std::error::Error;
use std::path::PathBuf;

use hypha_app::{Checked, Counted, Halt, Setting, begin, cycle, snapshot};
use hypha_domain::answers::Code;
use hypha_testkit::fresh;

use super::{Fleet, driven, goal, ran, task};
use crate::common::{NOW, claim, project};

fn argv(name: &str) -> Vec<String> {
    ["/bin/hypha", "work", name].map(str::to_owned).to_vec()
}

fn said(setting: &Setting) -> Result<(String, i64), Box<dyn Error>> {
    let drive = snapshot(&setting.directory, NOW)?.drive;
    Ok((drive.said, drive.said_at))
}

#[test]
fn a_project_that_is_off_starts_nothing_and_says_nothing() -> Result<(), Box<dyn Error>> {
    let setting = project("cycle-off")?;
    task(&setting, "t-0001")?;
    let mut fleet = Fleet::default();
    assert_eq!(
        cycle(&setting, NOW, "/bin/hypha", &mut fleet, &mut Counted::default())?,
        None
    );
    assert_eq!(fleet.started, Vec::<(Vec<String>, PathBuf)>::new());
    Ok(())
}

#[test]
fn a_cycle_starts_hypha_work_in_the_project_for_each_slot_and_says_so() -> Result<(), Box<dyn Error>> {
    let setting = project("cycle-starts")?;
    task(&setting, "t-0001")?;
    task(&setting, "t-0002")?;
    driven(&setting, NOW, 2, 10)?;
    let mut fleet = Fleet::default();
    assert_eq!(
        cycle(&setting, NOW + 1, "/bin/hypha", &mut fleet, &mut Counted::default())?.as_deref(),
        Some("started a1, a2")
    );
    let expected: Vec<(Vec<String>, PathBuf)> = ["a1", "a2"]
        .map(|name| (argv(name), setting.directory.clone()))
        .to_vec();
    assert_eq!(fleet.started, expected);
    assert_eq!(said(&setting)?, ("started a1, a2".to_owned(), NOW + 1));
    claim(&setting, "t-0001", "a1", 0, NOW + 900)?;
    claim(&setting, "t-0002", "a2", 0, NOW + 900)?;
    let waits =
        cycle(&setting, NOW + 2, "/bin/hypha", &mut fleet, &mut Counted::default())?.ok_or("nothing was said")?;
    assert!(waits.starts_with("no goal is open: "), "{waits}");
    assert_eq!(fleet.started.len(), 2);
    Ok(())
}

#[test]
fn what_a_cycle_said_is_kept_once_until_it_says_something_else() -> Result<(), Box<dyn Error>> {
    let setting = project("cycle-said")?;
    task(&setting, "t-0001")?;
    driven(&setting, NOW, 1, 10)?;
    let mut fleet = Fleet::default();
    cycle(&setting, NOW + 1, "/bin/hypha", &mut fleet, &mut Counted::default())?;
    cycle(&setting, NOW + 5, "/bin/hypha", &mut fleet, &mut Counted::default())?;
    assert_eq!(said(&setting)?, ("started a1".to_owned(), NOW + 1));
    begin(&setting, "a1", "agent", NOW)?;
    task(&setting, "t-0002")?;
    cycle(&setting, NOW + 9, "/bin/hypha", &mut fleet, &mut Counted::default())?;
    assert_eq!(said(&setting)?, ("started a1".to_owned(), NOW + 1));
    Ok(())
}

#[test]
fn an_agent_that_does_not_start_is_named_beside_those_that_did() -> Result<(), Box<dyn Error>> {
    let setting = project("cycle-broken")?;
    task(&setting, "t-0001")?;
    task(&setting, "t-0002")?;
    driven(&setting, NOW, 2, 10)?;
    let mut fleet = Fleet {
        broken: true,
        ..Fleet::default()
    };
    assert_eq!(
        cycle(&setting, NOW, "/bin/hypha", &mut fleet, &mut Counted::default())?.as_deref(),
        Some("started a1; a2 did not start: no such program")
    );
    begin(&setting, "a1", "agent", NOW)?;
    assert_eq!(
        cycle(&setting, NOW, "/bin/hypha", &mut fleet, &mut Counted::default())?.as_deref(),
        Some("a2 did not start: no such program")
    );
    Ok(())
}

#[test]
fn a_pause_is_said_when_the_runs_are_spent_and_work_is_left() -> Result<(), Box<dyn Error>> {
    let setting = project("cycle-paused")?;
    task(&setting, "t-0001")?;
    driven(&setting, NOW, 1, 1)?;
    ran(&setting, NOW + 1)?;
    let mut fleet = Fleet::default();
    let paused =
        cycle(&setting, NOW + 2, "/bin/hypha", &mut fleet, &mut Counted::default())?.ok_or("no pause was said")?;
    assert!(paused.starts_with("paused after 1 runs, with work left: "), "{paused}");
    assert_eq!(fleet.started, Vec::<(Vec<String>, PathBuf)>::new());
    assert_eq!(said(&setting)?, (paused, NOW + 2));
    Ok(())
}

#[test]
fn with_nothing_to_start_and_nothing_running_the_cycle_says_what_it_waits_for() -> Result<(), Box<dyn Error>> {
    let setting = project("cycle-still")?;
    driven(&setting, NOW, 1, 10)?;
    let mut fleet = Fleet::default();
    let none =
        cycle(&setting, NOW + 1, "/bin/hypha", &mut fleet, &mut Counted::default())?.ok_or("nothing was said")?;
    assert!(none.starts_with("no goal is open: "), "{none}");
    goal(&setting, "g-0001")?;
    ran(&setting, NOW + 2)?;
    let mut second = Fleet::default();
    let planned =
        cycle(&setting, NOW + 3, "/bin/hypha", &mut second, &mut Counted::default())?.ok_or("nothing was said")?;
    assert!(planned.starts_with("started a2"), "{planned}");
    Ok(())
}

#[test]
fn a_cycle_outside_a_project_fails_as_missing() -> Result<(), Box<dyn Error>> {
    let setting = Setting {
        directory: fresh!("cycle-nowhere")?,
        ..project("cycle-elsewhere")?
    };
    let failure = cycle(
        &setting,
        NOW,
        "/bin/hypha",
        &mut Fleet::default(),
        &mut Counted::default(),
    )
    .err()
    .ok_or("cycled without a project")?;
    assert_eq!(failure.code, Code::Missing);
    Ok(())
}

#[test]
fn a_cycle_after_three_runs_that_never_called_hypha_starts_nothing_and_says_what_to_check() -> Result<(), Box<dyn Error>>
{
    let setting = project("cycle-silenced")?;
    task(&setting, "t-0001")?;
    driven(&setting, NOW, 2, 10)?;
    let site = hypha_store::find(&setting.directory)?;
    for name in ["a1", "a2", "a3"] {
        let job = hypha_domain::values::Job {
            ended_at: NOW + 1,
            ending: format!("{name} ended with exit code 0"),
            result: "silent".to_owned(),
            ..hypha_domain::values::Job::new(name, "work", "t-0001", NOW)
        };
        hypha_store::write(&site, |ledger| {
            let n = ledger.start_job(&job)?;
            ledger.end_job(&hypha_domain::values::Job { n, ..job.clone() })
        })?;
    }
    let mut fleet = Fleet::default();
    let notice = cycle(&setting, NOW + 2, "/bin/hypha", &mut fleet, &mut Counted::default())?;
    assert_eq!(notice, Some(hypha_domain::schedule::silenced(3)));
    assert_eq!(fleet.started, Vec::<(Vec<String>, PathBuf)>::new());
    Ok(())
}

#[test]
fn a_step_of_the_cycle_that_fails_is_said_with_its_reason_and_the_agents_start_all_the_same()
-> Result<(), Box<dyn Error>> {
    let setting = project("cycle-failing-step")?;
    task(&setting, "t-0001")?;
    driven(&setting, NOW, 1, 10)?;
    let site = hypha_store::find(&setting.directory)?;
    std::fs::create_dir_all(site.store.with_file_name("checks").join("g-0001.log"))?;
    let mut fleet = Fleet {
        ended: vec![Checked {
            goal: "g-0001".to_owned(),
            command: "cargo test".to_owned(),
            ending: Ok(Halt::Code(0)),
        }],
        ..Fleet::default()
    };
    let notice =
        cycle(&setting, NOW + 1, "/bin/hypha", &mut fleet, &mut Counted::default())?.ok_or("nothing was said")?;
    assert!(notice.starts_with("the check of goals failed: "), "{notice}");
    assert!(notice.ends_with("; started a1"), "{notice}");
    assert_eq!(fleet.started.len(), 1);
    Ok(())
}
