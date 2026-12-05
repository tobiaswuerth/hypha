use std::error::Error;

use hypha_app::{Arguments, Call, Counted, NEXT, Setting, begin, perform, snapshot, tick};
use hypha_domain::audit::Trouble;
use hypha_domain::relations::Relation;
use hypha_domain::schedule::Tick;
use hypha_domain::values::Link;
use hypha_store::{find, write};

use super::{driven, goal, limits, start, task};
use crate::common::{NOW, claim, named, project};

const ROUND: i64 = 600;

fn planned(setting: &Setting) -> Result<(), Box<dyn Error>> {
    goal(setting, "g-0001")?;
    for id in ["t-0001", "t-0002", "t-0003"] {
        task(setting, id)?;
    }
    let site = find(&setting.directory)?;
    write(&site, |ledger| {
        for id in ["t-0001", "t-0002", "t-0003"] {
            ledger.insert_link(&Link::new(id, Relation::PartOf, "g-0001"))?;
        }
        Ok(())
    })?;
    for id in ["t-0001", "t-0002", "t-0003"] {
        claim(setting, id, "b", 0, NOW + 3 * ROUND)?;
    }
    Ok(())
}

fn cycle(setting: &Setting, after_round: bool) -> Result<(), Box<dyn Error>> {
    let site = find(&setting.directory)?;
    write(&site, |ledger| {
        let seq = if after_round { ledger.newest()? + 1 } else { 0 };
        ledger.insert_link(&Link {
            seq,
            ..Link::new("t-0001", Relation::Blocks, "t-0002")
        })?;
        ledger.insert_link(&Link {
            seq,
            ..Link::new("t-0002", Relation::Blocks, "t-0001")
        })
    })?;
    Ok(())
}

fn planning_round(setting: &Setting) -> Result<(), Box<dyn Error>> {
    let call = Call {
        arguments: Arguments::default().with("claim", true),
        ..named(setting, "a", NOW)
    };
    perform(&NEXT, &call)?;
    Ok(())
}

fn ticked(setting: &Setting, now: i64) -> Result<Tick, Box<dyn Error>> {
    Ok(tick(setting, now, NOW, &limits(2, 10), &mut Counted::default())?)
}

#[test]
fn a_cycle_made_after_the_last_planning_round_makes_a_new_round_due() -> Result<(), Box<dyn Error>> {
    let setting = project("wait-news")?;
    planned(&setting)?;
    planning_round(&setting)?;
    assert_eq!(ticked(&setting, NOW + ROUND + 1)?, Tick::Still(1));
    cycle(&setting, true)?;
    assert_eq!(ticked(&setting, NOW + ROUND + 1)?, start(&["a1"]));
    Ok(())
}

#[test]
fn a_cycle_the_last_planning_round_saw_is_no_news() -> Result<(), Box<dyn Error>> {
    let setting = project("wait-old")?;
    planned(&setting)?;
    cycle(&setting, false)?;
    planning_round(&setting)?;
    assert_eq!(ticked(&setting, NOW + ROUND + 1)?, Tick::Still(1));
    Ok(())
}

#[test]
fn a_cycle_makes_a_round_due_beside_a_running_worker_too() -> Result<(), Box<dyn Error>> {
    let setting = project("wait-busy")?;
    planned(&setting)?;
    planning_round(&setting)?;
    begin(&setting, "b", "agent", NOW)?;
    assert_eq!(ticked(&setting, NOW + ROUND + 1)?, Tick::Still(1));
    cycle(&setting, true)?;
    assert_eq!(ticked(&setting, NOW + ROUND + 1)?, start(&["a1"]));
    Ok(())
}

#[test]
fn a_driven_project_shows_the_human_a_cycle_only_after_a_planning_round_left_it() -> Result<(), Box<dyn Error>> {
    let setting = project("wait-human")?;
    planned(&setting)?;
    cycle(&setting, false)?;
    driven(&setting, NOW, 1, 10)?;
    let shown = |now: i64| -> Result<usize, Box<dyn Error>> {
        Ok(snapshot(&setting.directory, now)?
            .concerns
            .iter()
            .filter(|concern| concern.trouble == Trouble::Deadlock)
            .count())
    };
    assert_eq!(shown(NOW)?, 0, "no round has seen it");
    planning_round(&setting)?;
    assert_eq!(shown(NOW + 1)?, 0, "the round is still planning");
    assert_eq!(shown(NOW + ROUND + 1)?, 1, "the round ended and left it");
    Ok(())
}
