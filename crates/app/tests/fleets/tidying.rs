use std::error::Error;

use hypha_app::{Counted, begin, cycle, tick};
use hypha_domain::kinds::Kind;
use hypha_domain::policy::{Key, USUAL};
use hypha_domain::schedule::{Limits, Tick};
use hypha_domain::values::{Job, Node};
use hypha_store::{find, write};

use super::{Fleet, driven, ran, start, task};
use crate::common::{NOW, project, seed};
use crate::limited::limited;
use crate::mess::messy;

fn eager(tidy_at: usize) -> Limits {
    Limits {
        workers: 3,
        runs: 10,
        policy: USUAL.with(Key::TidyAt, tidy_at),
    }
}

#[test]
fn a_busy_project_tidies_a_small_mess_in_a_spare_slot_and_a_large_one_beside_its_workers() -> Result<(), Box<dyn Error>>
{
    let setting = project("tidy-busy")?;
    messy(&setting)?;
    task(&setting, "t-0009")?;
    let mut counted = Counted::default();
    let single = Limits { workers: 1, ..eager(6) };
    assert_eq!(
        tick(&setting, NOW, NOW, &single, &mut counted)?,
        start(&["a1"]),
        "six items are the count of the policy, and the ready task keeps the only slot"
    );
    assert_eq!(
        tick(&setting, NOW, NOW, &eager(6), &mut counted)?,
        start(&["a1", "a2"]),
        "a slot the ready task leaves free tidies a mess of the policy's count"
    );
    assert_eq!(
        tick(&setting, NOW, NOW, &eager(3), &mut counted)?,
        start(&["a1", "a2"]),
        "twice the count is a large mess: a tidy run takes a free slot beside the task"
    );
    Ok(())
}

#[test]
fn only_one_tidy_run_lives_at_a_time_and_the_next_waits_for_a_change_after_it_ended() -> Result<(), Box<dyn Error>> {
    let setting = project("tidy-one")?;
    messy(&setting)?;
    task(&setting, "t-0009")?;
    begin(&setting, "a1", "agent", NOW)?;
    let site = find(&setting.directory)?;
    let n = write(&site, |ledger| ledger.start_job(&Job::new("a1", "tidy", "", NOW)))?;
    let mut counted = Counted::default();
    assert_eq!(
        tick(&setting, NOW + 1, NOW, &eager(3), &mut counted)?,
        start(&["a2"]),
        "the live tidy run is the only one, so only the ready task starts"
    );
    write(&site, |ledger| {
        ledger.end_job(&Job {
            n,
            ended_at: NOW + 2,
            result: "tidied".to_owned(),
            ..Job::new("a1", "tidy", "", NOW)
        })
    })?;
    hypha_app::finish(&setting, "a1")?;
    assert_eq!(
        tick(&setting, NOW + 3, NOW, &eager(3), &mut counted)?,
        start(&["a2"]),
        "the graph did not change since the tidy run ended"
    );
    seed(&setting, Node::new("f-0099", Kind::Finding, "Anything new"), "c")?;
    assert_eq!(
        tick(&setting, NOW + 4, NOW, &eager(3), &mut counted)?,
        start(&["a2", "a3"]),
        "a change calls the next tidy run"
    );
    Ok(())
}

#[test]
fn an_area_is_tidied_once_it_is_as_far_behind_its_summary_as_the_fixed_threshold_says() -> Result<(), Box<dyn Error>> {
    let setting = project("tidy-summaries")?;
    for at in 0..9 {
        let found = Node {
            area: "eval".to_owned(),
            refs: vec!["scores.csv".to_owned()],
            ..Node::new(&format!("f-eval{at:03}"), Kind::Finding, &format!("eval {at} drifts"))
        };
        seed(&setting, found, "a")?;
    }
    limited(&setting, &["tidy_at=1"])?;
    driven(&setting, NOW, 1, 10)?;
    let mut fleet = Fleet::default();
    cycle(&setting, NOW + 1, "/bin/hypha", &mut fleet, &mut Counted::default())?;
    assert_eq!(fleet.started.len(), 0, "nine nodes are one short of the threshold");
    let tenth = Node {
        area: "eval".to_owned(),
        refs: vec!["scores.csv".to_owned()],
        ..Node::new("f-eval009", Kind::Finding, "eval 9 drifts")
    };
    seed(&setting, tenth, "a")?;
    cycle(&setting, NOW + 2, "/bin/hypha", &mut fleet, &mut Counted::default())?;
    assert_eq!(fleet.started.len(), 1);
    Ok(())
}

#[test]
fn the_runs_the_policy_names_since_the_last_summary_of_the_project_call_a_tidy_run_for_the_next()
-> Result<(), Box<dyn Error>> {
    let setting = project("tidy-overview")?;
    for at in [NOW - 3, NOW - 2, NOW - 1] {
        ran(&setting, at)?;
    }
    let every = |runs: usize| Limits {
        policy: USUAL.with(Key::Overview, runs),
        ..eager(5)
    };
    assert_eq!(
        tick(&setting, NOW, NOW, &every(0), &mut Counted::default())?,
        Tick::Still(0)
    );
    assert_eq!(
        tick(&setting, NOW, NOW, &every(4), &mut Counted::default())?,
        Tick::Still(0)
    );
    assert_eq!(
        tick(&setting, NOW, NOW, &every(3), &mut Counted::default())?,
        start(&["a4"])
    );
    let made = Node {
        created_at: NOW,
        body: "nothing yet".to_owned(),
        ..Node::new("s-0001", Kind::Summary, "Nothing is planned yet")
    };
    seed(&setting, made, "a1")?;
    assert_eq!(
        tick(&setting, NOW, NOW, &every(3), &mut Counted::default())?,
        Tick::Still(0)
    );
    Ok(())
}
