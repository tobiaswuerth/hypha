use std::error::Error;

use hypha_app::{Arguments, Call, Counted, NEXT, Setting, cycle, perform, snapshot};
use hypha_domain::audit::Trouble;
use hypha_domain::kinds::Kind;
use hypha_domain::planning::PLAN;
use hypha_domain::schedule::silenced;
use hypha_domain::values::{Job, Node};
use hypha_store::{find, read, write};

use super::proofs::{checked_goal, checking};
use super::{Fleet, driven, task};
use crate::common::{NOW, claim, named, project, seed};
use crate::limited::limited;
use crate::mess::messy;

fn silent_runs(setting: &Setting, names: &[&str]) -> Result<(), Box<dyn Error>> {
    let site = find(&setting.directory)?;
    for name in names {
        let job = Job {
            ended_at: NOW + 1,
            ending: format!("{name} ended with exit code 0"),
            result: "silent".to_owned(),
            ..Job::new(name, "work", "t-0001", NOW)
        };
        write(&site, |ledger| {
            let n = ledger.start_job(&job)?;
            ledger.end_job(&Job { n, ..job.clone() })
        })?;
    }
    Ok(())
}

fn concerned(setting: &Setting, now: i64, trouble: Trouble) -> Result<Vec<String>, Box<dyn Error>> {
    let concerns = snapshot(&setting.directory, now)?.concerns;
    Ok(concerns
        .into_iter()
        .filter(|concern| concern.trouble == trouble)
        .map(|concern| concern.subject)
        .collect())
}

#[test]
fn the_scheduler_stops_after_as_many_silent_runs_in_a_row_as_the_policy_allows() -> Result<(), Box<dyn Error>> {
    let setting = project("policy-silent")?;
    task(&setting, "t-0001")?;
    limited(&setting, &["silent=4"])?;
    driven(&setting, NOW, 2, 10)?;
    silent_runs(&setting, &["a1", "a2", "a3"])?;
    let mut fleet = Fleet::default();
    let before = cycle(&setting, NOW + 2, 3, "/bin/hypha", &mut fleet, &mut Counted::default())?;
    assert_eq!(
        before.as_deref().map(|notice| notice.starts_with("started ")),
        Some(true)
    );
    silent_runs(&setting, &["a4"])?;
    let after = cycle(&setting, NOW + 3, 3, "/bin/hypha", &mut fleet, &mut Counted::default())?;
    assert_eq!(after, Some(silenced(4)));
    assert_eq!(fleet.started.len(), 1);
    Ok(())
}

#[test]
fn the_scheduler_tidies_from_as_many_items_as_the_policy_asks() -> Result<(), Box<dyn Error>> {
    let setting = project("policy-tidy")?;
    messy(&setting)?;
    limited(&setting, &["tidy_at=7"])?;
    driven(&setting, NOW, 2, 10)?;
    let mut fleet = Fleet::default();
    cycle(&setting, NOW + 1, 3, "/bin/hypha", &mut fleet, &mut Counted::default())?;
    assert_eq!(fleet.started.len(), 0);
    limited(&setting, &["tidy_at=6"])?;
    cycle(&setting, NOW + 2, 3, "/bin/hypha", &mut fleet, &mut Counted::default())?;
    assert_eq!(fleet.started.len(), 1);
    Ok(())
}

#[test]
fn an_area_is_summarised_once_it_is_as_far_behind_as_the_policy_says() -> Result<(), Box<dyn Error>> {
    let setting = project("policy-summaries")?;
    for at in 0..6 {
        let found = Node {
            area: "eval".to_owned(),
            refs: vec!["scores.csv".to_owned()],
            ..Node::new(&format!("f-eval{at:03}"), Kind::Finding, &format!("eval {at} drifts"))
        };
        seed(&setting, found, "a")?;
    }
    let titles = |setting: &Setting| -> Result<usize, Box<dyn Error>> {
        let nodes = snapshot(&setting.directory, NOW)?.nodes;
        Ok(nodes.iter().filter(|node| node.title.starts_with("Summarise ")).count())
    };
    assert_eq!(concerned(&setting, NOW, Trouble::Behind)?.len(), 0);
    limited(&setting, &["summary_after=6"])?;
    assert_eq!(concerned(&setting, NOW, Trouble::Behind)?.len(), 1);
    limited(&setting, &["summary_after=7"])?;
    driven(&setting, NOW, 1, 10)?;
    let mut fleet = Fleet::default();
    cycle(&setting, NOW + 1, 3, "/bin/hypha", &mut fleet, &mut Counted::default())?;
    assert_eq!(titles(&setting)?, 0);
    limited(&setting, &["summary_after=6"])?;
    cycle(&setting, NOW + 2, 3, "/bin/hypha", &mut fleet, &mut Counted::default())?;
    assert_eq!(titles(&setting)?, 1);
    Ok(())
}

#[test]
fn a_check_runs_again_after_as_many_seconds_as_the_policy_says() -> Result<(), Box<dyn Error>> {
    let setting = project("policy-proof")?;
    checked_goal(&setting, "cargo test")?;
    limited(&setting, &["proof_seconds=10"])?;
    driven(&setting, NOW, 1, 10)?;
    let mut fleet = checking(1, "FAILED\n");
    let mut counted = Counted::default();
    cycle(&setting, NOW + 1, 3, "/bin/hypha", &mut fleet, &mut counted)?;
    cycle(&setting, NOW + 2, 3, "/bin/hypha", &mut fleet, &mut counted)?;
    let finding = Arguments::default()
        .with("kind", "finding")
        .with("title", "The budget warning needs the month")
        .with("refs", "tally/cli.py");
    let call = Call {
        arguments: finding,
        ..named(&setting, "b", NOW + 3)
    };
    perform(&hypha_app::ADD, &call)?;
    cycle(&setting, NOW + 10, 3, "/bin/hypha", &mut fleet, &mut counted)?;
    assert_eq!(fleet.proved.len(), 1);
    cycle(&setting, NOW + 11, 3, "/bin/hypha", &mut fleet, &mut counted)?;
    assert_eq!(fleet.proved.len(), 2);
    Ok(())
}

#[test]
fn a_planner_keeps_its_round_for_as_many_seconds_as_the_policy_says() -> Result<(), Box<dyn Error>> {
    let setting = project("policy-plan")?;
    seed(
        &setting,
        Node::new("g-0001", Kind::Goal, "Cut the import time"),
        "human",
    )?;
    limited(&setting, &["plan_seconds=120"])?;
    let call = Call {
        arguments: Arguments::default().with("claim", true),
        ..named(&setting, "a", NOW)
    };
    perform(&NEXT, &call)?;
    let site = find(&setting.directory)?;
    let held = read(&site, |ledger| ledger.lease(PLAN))?.ok_or("no round was taken")?;
    assert_eq!((held.owner.as_str(), held.until), ("a", NOW + 120));
    Ok(())
}

#[test]
fn a_task_is_idle_or_long_held_after_as_many_seconds_as_the_policy_says() -> Result<(), Box<dyn Error>> {
    let setting = project("policy-troubles")?;
    task(&setting, "t-0001")?;
    task(&setting, "t-0002")?;
    claim(&setting, "t-0002", "b", 0, NOW + 4_000)?;
    assert_eq!(concerned(&setting, NOW + 1_800, Trouble::Idle)?.len(), 0);
    assert_eq!(concerned(&setting, NOW + 1_800, Trouble::Long)?.len(), 0);
    limited(&setting, &["idle_seconds=1800", "long_seconds=1800"])?;
    let idle = concerned(&setting, NOW + 1_800, Trouble::Idle)?;
    assert_eq!(idle.len(), 1, "{idle:?}");
    assert!(idle.iter().all(|subject| subject.starts_with("t-0001 ")), "{idle:?}");
    let long = concerned(&setting, NOW + 1_800, Trouble::Long)?;
    assert_eq!(long.len(), 1, "{long:?}");
    assert!(
        long.iter().all(|subject| subject.starts_with("b on t-0002")),
        "{long:?}"
    );
    Ok(())
}
