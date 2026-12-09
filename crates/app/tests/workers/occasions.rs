use std::error::Error;

use hypha_app::{Order, Setting, work};
use hypha_domain::drive::Drive;
use hypha_domain::flow::{Intervals, Setup, flow};
use hypha_domain::kinds::Kind;
use hypha_domain::policy::USUAL;
use hypha_domain::profiles::{PROFILES, usual};
use hypha_domain::relations::Relation;
use hypha_domain::statuses::Status;
use hypha_domain::values::{Link, Node};
use hypha_store::{find, write};

use super::{Act, order, worker};
use crate::common::{NOW, claim, project, seed};
use crate::limited::limited;
use crate::mess::messy;

type Build = fn(&Setting) -> Result<(), Box<dyn Error>>;

struct Case {
    state: &'static str,
    role: &'static str,
    build: Build,
    together: bool,
}

fn goal(setting: &Setting, id: &str) -> Result<(), Box<dyn Error>> {
    let node = Node {
        criterion: "a note says it is reached".to_owned(),
        ..Node::new(id, Kind::Goal, "A goal of the project")
    };
    seed(setting, node, "human")
}

fn part(setting: &Setting, task: &str, goal: &str) -> Result<(), Box<dyn Error>> {
    let site = find(&setting.directory)?;
    write(&site, |ledger| {
        ledger.insert_link(&Link::new(task, Relation::PartOf, goal))
    })?;
    Ok(())
}

fn with_task(setting: &Setting, tag: &str, status: Status) -> Result<(), Box<dyn Error>> {
    let (goal_id, task_id) = (format!("g-{tag}"), format!("t-{tag}"));
    goal(setting, &goal_id)?;
    let task = Node {
        status,
        criterion: "a note says it is done".to_owned(),
        ..Node::new(&task_id, Kind::Task, "A step of the goal")
    };
    seed(setting, task, "human")?;
    part(setting, &task_id, &goal_id)
}

fn named(setting: &Setting) -> Result<(), Box<dyn Error>> {
    seed(
        setting,
        Node::new("t-held", Kind::Task, "The task the order names"),
        "human",
    )
}

fn reviewing(setting: &Setting) -> Result<(), Box<dyn Error>> {
    let done = Node {
        status: Status::Done,
        ..Node::new("t-rev", Kind::Task, "A settled task")
    };
    seed(setting, done, "human")?;
    let finding = Node {
        refs: vec!["src/tables.rs#L1".to_owned()],
        ..Node::new("f-rev", Kind::Finding, "A fact nobody checked")
    };
    seed(setting, finding, "c")?;
    let site = find(&setting.directory)?;
    write(&site, |ledger| {
        ledger.insert_link(&Link::new("f-rev", Relation::DerivedFrom, "t-rev"))
    })?;
    Ok(())
}

fn settled_with_a_ready_task(setting: &Setting) -> Result<(), Box<dyn Error>> {
    with_task(setting, "settled-a", Status::Done)?;
    with_task(setting, "ready-a", Status::Open)
}

fn bare_with_a_ready_task(setting: &Setting) -> Result<(), Box<dyn Error>> {
    goal(setting, "g-bare-a")?;
    with_task(setting, "ready-b", Status::Open)
}

fn ready(setting: &Setting) -> Result<(), Box<dyn Error>> {
    with_task(setting, "ready-c", Status::Open)
}

fn crowded(setting: &Setting) -> Result<(), Box<dyn Error>> {
    messy(setting)?;
    limited(setting, &["tidy_at=3"])
}

fn busy(setting: &Setting) -> Result<(), Box<dyn Error>> {
    with_task(setting, "busy", Status::Open)?;
    claim(setting, "t-busy", "z", 0, NOW + 900)
}

const CASES: [Case; 7] = [
    Case {
        state: "held",
        role: "work",
        build: named,
        together: true,
    },
    Case {
        state: "heavy",
        role: "tidy",
        build: crowded,
        together: true,
    },
    Case {
        state: "unplanned",
        role: "plan",
        build: settled_with_a_ready_task,
        together: true,
    },
    Case {
        state: "ready",
        role: "work",
        build: ready,
        together: true,
    },
    Case {
        state: "unreviewed",
        role: "review",
        build: reviewing,
        together: true,
    },
    Case {
        state: "news",
        role: "plan",
        build: busy,
        together: true,
    },
    Case {
        state: "messy",
        role: "tidy",
        build: messy,
        together: true,
    },
];

fn tried() -> Vec<(String, String)> {
    let roles: Vec<_> = PROFILES.iter().map(usual).collect();
    let drawn = flow(&Setup {
        policy: &USUAL,
        drive: &Drive::default(),
        roles: &roles,
        intervals: Intervals {
            beat_seconds: 3,
            run_beat_milliseconds: 1_000,
            claim_seconds: 900,
        },
    });
    let mut calls: Vec<_> = drawn
        .edges
        .into_iter()
        .filter(|edge| edge.from.starts_with("state:") && edge.to.starts_with("role:") && edge.order > 0)
        .collect();
    calls.sort_by_key(|edge| edge.order);
    calls
        .into_iter()
        .map(|edge| {
            let state = edge.from.trim_start_matches("state:").to_owned();
            (state, edge.to.trim_start_matches("role:").to_owned())
        })
        .collect()
}

fn called(name: &str, cases: &[&Case], task: Option<&str>) -> Result<String, Box<dyn Error>> {
    let setting = project(name)?;
    for case in cases {
        (case.build)(&setting)?;
    }
    let hand = worker(&setting, Act::Leaves);
    let ordered = Order {
        task: task.map(str::to_owned),
        ..order("a")
    };
    work(&setting, &ordered, &hand)?;
    let role = hand.role.borrow().clone();
    Ok(role)
}

#[test]
fn the_flow_tries_the_occasions_in_the_order_a_job_assigns_them() {
    let expected: Vec<(String, String)> = CASES
        .iter()
        .map(|case| (case.state.to_owned(), case.role.to_owned()))
        .collect();
    assert_eq!(tried(), expected);
}

#[test]
fn of_two_occasions_that_hold_together_the_job_takes_the_one_the_flow_tries_first() -> Result<(), Box<dyn Error>> {
    for (at, pair) in CASES.windows(2).enumerate() {
        let [first, second] = pair else {
            return Err("no pair".into());
        };
        if !first.together {
            continue;
        }
        let task = (at == 0).then_some("t-held");
        let name = format!("occasion-{at}");
        let taken = called(&name, &[first, second], task)?;
        assert_eq!(taken, first.role, "{} before {}", first.state, second.state);
    }
    Ok(())
}

#[test]
fn a_ready_task_is_worked_before_the_graph_is_tidied() -> Result<(), Box<dyn Error>> {
    let ready = CASES.iter().find(|case| case.state == "ready").ok_or("no ready case")?;
    let tidy = CASES.iter().find(|case| case.state == "messy").ok_or("no messy case")?;
    assert_eq!(called("occasion-tidy-last", &[ready, tidy], None)?, "work");
    assert_eq!(called("occasion-tidy-alone", &[tidy], None)?, "tidy");
    Ok(())
}

#[test]
fn with_no_task_ready_the_findings_are_reviewed_before_a_settled_goal_is_checked() -> Result<(), Box<dyn Error>> {
    let reviewed = CASES
        .iter()
        .find(|case| case.state == "unreviewed")
        .ok_or("no unreviewed case")?;
    let checked = Case {
        state: "settled",
        role: "plan",
        build: |setting| with_task(setting, "settled-b", Status::Done),
        together: true,
    };
    assert_eq!(called("occasion-review-first", &[reviewed, &checked], None)?, "review");
    Ok(())
}

#[test]
fn when_nothing_holds_the_job_ends_at_once_as_the_last_edge_of_the_flow_says() -> Result<(), Box<dyn Error>> {
    let setting = project("occasion-rest")?;
    let hand = worker(&setting, Act::Leaves);
    let said = work(&setting, &order("a"), &hand)?;
    assert!(said.starts_with("nothing for a to do"), "{said}");
    assert_eq!(hand.role.borrow().as_str(), "");
    Ok(())
}

#[test]
fn a_goal_with_no_open_task_and_one_with_every_task_settled_are_both_planned() -> Result<(), Box<dyn Error>> {
    assert_eq!(
        called("occasion-bare-goal", &[&unplanned(bare_with_a_ready_task)], None)?,
        "plan"
    );
    assert_eq!(
        called("occasion-settled-goal", &[&unplanned(settled_alone)], None)?,
        "plan"
    );
    Ok(())
}

fn unplanned(build: Build) -> Case {
    Case {
        state: "unplanned",
        role: "plan",
        build,
        together: true,
    }
}

fn settled_alone(setting: &Setting) -> Result<(), Box<dyn Error>> {
    with_task(setting, "settled-b", Status::Done)
}
