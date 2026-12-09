use std::error::Error;

use hypha_app::{Arguments, CONCLUDE, Call, NEXT, Setting, perform};
use hypha_domain::kinds::Kind;
use hypha_domain::planning::PLAN;
use hypha_domain::relations::Relation;
use hypha_domain::statuses::Status;
use hypha_domain::values::{HUMAN, Job, Lease, Link, Node};
use hypha_store::{find, write};

use super::lost::{LOST_AT, cycled, held, rested, standing};
use super::{Fleet, driven, goal, task};
use crate::common::{NOW, named, project, seed};

const TAIL: &str = ". Answer what the view lists under Needs you, give a hint, or press Start to plan anew";

fn waits(setting: &Setting, ends: &[(&str, &str)]) -> Result<(), Box<dyn Error>> {
    let site = find(&setting.directory)?;
    write(&site, |ledger| {
        for (source, target) in ends {
            ledger.insert_link(&Link::new(source, Relation::PartOf, target))?;
        }
        Ok(())
    })?;
    Ok(())
}

#[test]
fn a_scheduler_that_waits_on_a_run_that_is_not_lost_yet_says_who_holds_the_task_and_when_it_is_free()
-> Result<(), Box<dyn Error>> {
    let setting = project("standing-held")?;
    held(&setting, "a1", "t-0001")?;
    let said = cycled(&setting, LOST_AT - 1, &mut Fleet::default())?;
    assert_eq!(
        said,
        Some(format!(
            "waits for you: t-0001 is held by a1, whose run went quiet: Hypha takes it back about 90 s after its last beat, planning has nothing new since its last round{TAIL}"
        ))
    );
    Ok(())
}

#[test]
fn a_scheduler_that_waits_names_each_task_of_an_open_goal_and_what_holds_it() -> Result<(), Box<dyn Error>> {
    let setting = project("standing-tasks")?;
    goal(&setting, "g-0001")?;
    task(&setting, "t-0001")?;
    task(&setting, "t-0003")?;
    let asked = Node {
        recipient: HUMAN.to_owned(),
        ..Node::new("q-0002", Kind::Question, "Which tables first")
    };
    seed(&setting, asked, "a1")?;
    let parked = Node {
        status: Status::Later,
        ..Node::new("t-0004", Kind::Task, "Parse views")
    };
    seed(&setting, parked, "human")?;
    waits(
        &setting,
        &[("t-0001", "g-0001"), ("t-0003", "g-0001"), ("t-0004", "g-0001")],
    )?;
    let site = find(&setting.directory)?;
    write(&site, |ledger| {
        ledger.insert_link(&Link::new("q-0002", Relation::Blocks, "t-0001"))?;
        ledger.insert_link(&Link::new("t-0001", Relation::Blocks, "t-0003"))?;
        for name in ["a2", "a3"] {
            let started = Job::new(name, "decide", "q-0002", NOW - 50);
            let job = Job {
                n: ledger.start_job(&started)?,
                ended_at: NOW - 40,
                result: "left".to_owned(),
                ..started
            };
            ledger.end_job(&job)?;
        }
        Ok(())
    })?;
    driven(&setting, NOW, 1, 10)?;
    rested(&setting)?;
    assert_eq!(
        cycled(&setting, NOW + 1, &mut Fleet::default())?,
        Some(format!(
            "waits for you: t-0001 waits on q-0002, t-0003 waits on t-0001, t-0004 is later, \
             planning has nothing new since its last round{TAIL}"
        ))
    );
    Ok(())
}

#[test]
fn a_scheduler_that_waits_on_a_planner_that_is_not_lost_yet_says_so() -> Result<(), Box<dyn Error>> {
    let setting = project("standing-planner")?;
    goal(&setting, "g-0001")?;
    driven(&setting, NOW, 1, 10)?;
    standing(&setting, "a1", "plan", "")?;
    let taken = Lease {
        name: PLAN.to_owned(),
        owner: "a1".to_owned(),
        until: LOST_AT + 500,
        seq: 0,
    };
    let site = find(&setting.directory)?;
    write(&site, |ledger| ledger.take_lease(&taken, NOW))?;
    assert_eq!(
        cycled(&setting, LOST_AT - 1, &mut Fleet::default())?,
        Some(
            "waits on work in progress, with nothing for you to do: planning is held by a1, whose run went quiet: Hypha takes it back about 90 s after its last beat"
                .to_owned()
        )
    );
    Ok(())
}

#[test]
fn only_the_first_few_tasks_are_named() -> Result<(), Box<dyn Error>> {
    let setting = project("standing-many")?;
    goal(&setting, "g-0001")?;
    for id in ["t-0001", "t-0002", "t-0003", "t-0004", "t-0005"] {
        let parked = Node {
            status: Status::Later,
            ..Node::new(id, Kind::Task, "Parse views")
        };
        seed(&setting, parked, "human")?;
        waits(&setting, &[(id, "g-0001")])?;
    }
    driven(&setting, NOW, 1, 10)?;
    rested(&setting)?;
    assert_eq!(
        cycled(&setting, NOW + 1, &mut Fleet::default())?,
        Some(format!(
            "waits for you: t-0001 is later, t-0002 is later, t-0003 is later, and 2 more, planning has nothing new \
             since its last round{TAIL}"
        ))
    );
    Ok(())
}

#[test]
fn a_planning_turn_the_human_took_by_hand_waits_for_the_human_until_conclude_gives_it_back()
-> Result<(), Box<dyn Error>> {
    let setting = project("standing-human")?;
    goal(&setting, "g-0001")?;
    driven(&setting, NOW, 1, 10)?;
    let human = named(&setting, HUMAN, NOW + 1);
    let claiming = Call {
        arguments: Arguments::default().with("claim", true),
        ..human.clone()
    };
    perform(&NEXT, &claiming)?;
    let mut fleet = Fleet::default();
    assert_eq!(
        cycled(&setting, NOW + 2, &mut fleet)?,
        Some(format!(
            "waits for you: planning is held by human, who plans by hand: HYPHA_AGENT=human hypha conclude gives it \
             back{TAIL}"
        ))
    );
    assert_eq!(fleet.started.len(), 0);
    perform(&CONCLUDE, &Call { now: NOW + 3, ..human })?;
    assert_eq!(cycled(&setting, NOW + 4, &mut fleet)?.as_deref(), Some("started a1"));
    Ok(())
}
