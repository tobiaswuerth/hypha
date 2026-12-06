use std::error::Error;
use std::fs;
use std::path::{Path, PathBuf};

use hypha_app::{Arguments, CLI_LEASE_SECONDS, Call, DRIVE, INIT, PLAYBOOK, POLICY, Setting, begin, flowing, perform};
use hypha_domain::answers::Code;
use hypha_domain::flow::Basis;
use hypha_domain::policy::{Key, USUAL};
use hypha_domain::values::Job;
use hypha_store::{find, write};
use hypha_testkit::fresh;

const NOW: i64 = 100_000;

fn project(name: &str, home: &Path) -> Result<Setting, Box<dyn Error>> {
    let setting = Setting {
        directory: fresh!(name)?,
        agent: None,
        role: None,
        lease: CLI_LEASE_SECONDS,
        run_end: None,
        home: home.to_path_buf(),
    };
    perform(&INIT, &Call::new(setting.clone(), NOW, 1, Arguments::default()))?;
    Ok(setting)
}

fn run(setting: &Setting, verb: &hypha_app::Verb, arguments: Arguments) -> Result<String, Box<dyn Error>> {
    Ok(perform(verb, &Call::new(setting.clone(), NOW, 3, arguments))?)
}

fn job(
    setting: &Setting,
    name: &str,
    role: &str,
    started: i64,
    ended: i64,
    result: &str,
) -> Result<(), Box<dyn Error>> {
    let site = find(&setting.directory)?;
    write(&site, |ledger| {
        let n = ledger.start_job(&Job::new(name, role, "", started))?;
        if ended > 0 {
            let done = Job {
                n,
                ended_at: ended,
                result: result.to_owned(),
                ..Job::new(name, role, "", started)
            };
            ledger.end_job(&done)?;
        }
        Ok(())
    })?;
    Ok(())
}

#[test]
fn a_fresh_project_flows_with_the_usual_limits_no_history_and_no_playbooks() -> Result<(), Box<dyn Error>> {
    let setting = project("flowing-fresh", &fresh!("flowing-fresh-home")?)?;
    let flowing = flowing(&setting, NOW, 3)?;
    assert_eq!(flowing.policy, USUAL);
    assert_eq!(flowing.drive.agents, 1);
    assert_eq!(flowing.spent, 0);
    assert_eq!(flowing.playbooks, []);
    assert_eq!(flowing.stats.jobs, 0);
    assert_eq!(flowing.stats.roles.len(), 4);
    assert!(flowing.flow.nodes.iter().any(|node| node.id == "role:work"));
    let beat = flowing
        .flow
        .nodes
        .iter()
        .flat_map(|node| node.limits.iter())
        .find(|bound| bound.key == "beat")
        .map(|bound| (bound.value, bound.source));
    assert_eq!(beat, Some((3, Basis::Fixed)));
    let run_beat = flowing
        .flow
        .nodes
        .iter()
        .flat_map(|node| node.limits.iter())
        .filter(|bound| bound.source == Basis::Fixed)
        .map(|bound| (bound.key.as_str(), bound.value))
        .collect::<Vec<_>>();
    assert_eq!(
        run_beat,
        [
            ("beat", 3),
            ("proof_seconds", 60),
            ("run_beat", 1_000),
            ("run_lapse", 30),
            ("run_lost", 90),
            ("claim", 900),
            ("summary_after", 10),
            ("plan_seconds", 600),
            ("plan_seconds", 600),
            ("idle_seconds", 86_400),
            ("long_seconds", 7_200)
        ]
    );
    Ok(())
}

#[test]
fn the_flow_carries_the_values_the_project_set_and_the_runs_spent_since_the_start() -> Result<(), Box<dyn Error>> {
    let setting = project("flowing-set", &fresh!("flowing-set-home")?)?;
    run(
        &setting,
        &POLICY,
        Arguments::default().with("set", vec!["reviews=6".to_owned()]),
    )?;
    run(
        &setting,
        &DRIVE,
        Arguments::default()
            .with("agents", 2_i64)
            .with("runs", 9_i64)
            .with("check-seconds", 77_i64)
            .with("command", "agent {brief}")
            .with("start", true),
    )?;
    job(&setting, "a1", "work", NOW + 5, NOW + 9, "concluded")?;
    let flowing = flowing(&setting, NOW + 10, 3)?;
    assert_eq!(flowing.policy.get(Key::Reviews), 6);
    assert_eq!((flowing.drive.agents, flowing.drive.check_seconds), (2, 77));
    assert_eq!(flowing.spent, 1);
    let limits: Vec<(&str, usize)> = flowing
        .flow
        .nodes
        .iter()
        .flat_map(|node| node.limits.iter())
        .filter(|bound| matches!(bound.key.as_str(), "reviews" | "agents" | "check_seconds"))
        .map(|bound| (bound.key.as_str(), bound.value))
        .collect();
    assert!(limits.contains(&("reviews", 6)), "{limits:?}");
    assert!(limits.contains(&("agents", 2)), "{limits:?}");
    assert!(limits.contains(&("check_seconds", 77)), "{limits:?}");
    Ok(())
}

#[test]
fn the_stats_count_the_jobs_of_the_log_and_the_runs_that_live_now() -> Result<(), Box<dyn Error>> {
    let setting = project("flowing-jobs", &fresh!("flowing-jobs-home")?)?;
    job(&setting, "a1", "plan", NOW, NOW + 30, "planned")?;
    job(&setting, "a2", "work", NOW + 40, NOW + 100, "concluded")?;
    job(&setting, "a3", "work", NOW + 120, 0, "")?;
    begin(&setting, "a3", "agent", NOW + 120)?;
    let flowing = flowing(&setting, NOW + 130, 3)?;
    assert_eq!(flowing.stats.jobs, 3);
    let work = flowing.stats.roles.iter().find(|stats| stats.role == "work");
    assert_eq!(
        work.map(|stats| (stats.runs, stats.live, stats.mean_seconds)),
        Some((2, 1, 60))
    );
    let moves: Vec<(&str, &str, usize)> = flowing
        .stats
        .transitions
        .iter()
        .map(|each| (each.from.as_str(), each.to.as_str(), each.count))
        .collect();
    assert_eq!(moves, [("plan", "work", 1), ("work", "work", 1)]);
    Ok(())
}

#[test]
fn the_playbooks_of_the_home_come_with_the_flow_each_read_or_marked_broken() -> Result<(), Box<dyn Error>> {
    let home = fresh!("flowing-books-home")?;
    let setting = project("flowing-books", &home)?;
    run(&setting, &PLAYBOOK, Arguments::default().with("export", "fast"))?;
    run(&setting, &PLAYBOOK, Arguments::default().with("default", "fast"))?;
    fs::write(home.join("playbooks").join("odd.txt"), "nonsense\n")?;
    let flowing = flowing(&setting, NOW, 3)?;
    let names: Vec<(&str, bool, bool)> = flowing
        .playbooks
        .iter()
        .map(|shelved| (shelved.name.as_str(), shelved.default, shelved.book.is_some()))
        .collect();
    assert_eq!(names, [("fast", true, true), ("odd", false, false)]);
    let problem = flowing.playbooks.get(1).ok_or("no second playbook")?.problem.clone();
    assert!(
        problem.starts_with("playbook odd line 1: a line stands before any section"),
        "{problem}"
    );
    Ok(())
}

#[test]
fn a_folder_without_a_project_is_refused_with_the_fix() -> Result<(), Box<dyn Error>> {
    let away = Setting {
        directory: fresh!("flowing-nowhere")?,
        agent: None,
        role: None,
        lease: CLI_LEASE_SECONDS,
        run_end: None,
        home: PathBuf::new(),
    };
    let failure = flowing(&away, NOW, 3).err().ok_or("flowed without a project")?;
    assert_eq!(failure.code, Code::Missing);
    assert!(failure.message.contains("run hypha init"), "{}", failure.message);
    Ok(())
}
