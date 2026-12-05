use std::error::Error;

use hypha_app::{Counted, Setting, cycle, snapshot};
use hypha_domain::ids::{MOST_ID_ATTEMPTS, mint};
use hypha_domain::kinds::Kind;
use hypha_domain::relations::Relation;
use hypha_domain::statuses::Status;
use hypha_domain::summaries::BEHIND_NODES;
use hypha_domain::values::{Link, Node};
use hypha_store::{find, write};

use super::{Fleet, driven};
use crate::common::{NOW, project, seed};

fn summaries(setting: &Setting) -> Result<Vec<Node>, Box<dyn Error>> {
    let mut nodes: Vec<Node> = snapshot(&setting.directory, NOW)?
        .nodes
        .into_iter()
        .filter(|node| node.title.starts_with("Summarise "))
        .collect();
    nodes.sort_by(|one, other| one.area.cmp(&other.area));
    Ok(nodes)
}

fn behind(setting: &Setting, area: &str) -> Result<(), Box<dyn Error>> {
    for at in 0..BEHIND_NODES {
        let found = Node {
            area: area.to_owned(),
            refs: vec!["scores.csv".to_owned()],
            ..Node::new(
                &format!("f-{area}{at:03}"),
                Kind::Finding,
                &format!("{area} {at} drifts"),
            )
        };
        seed(setting, found, "a")?;
    }
    Ok(())
}

fn occupied(setting: &Setting, entropy: u64) -> Result<(), Box<dyn Error>> {
    for attempt in 0..MOST_ID_ATTEMPTS {
        let dropped = Node {
            status: Status::Dropped,
            ..Node::new(&mint(Kind::Task, entropy, 0, attempt)?, Kind::Task, "Occupies an id")
        };
        seed(setting, dropped, "human")?;
    }
    Ok(())
}

#[test]
fn a_driven_project_adds_once_the_task_that_summarises_an_area_far_behind_its_summary() -> Result<(), Box<dyn Error>> {
    let setting = project("cycle-tends")?;
    for area in ["eval", "load"] {
        behind(&setting, area)?;
    }
    let mut fleet = Fleet::default();
    assert_eq!(
        cycle(&setting, NOW + 1, 3, "/bin/hypha", &mut fleet, &mut Counted::default())?,
        None,
        "nobody drives it"
    );
    assert_eq!(summaries(&setting)?, []);
    driven(&setting, NOW, 1, 10)?;
    let said =
        cycle(&setting, NOW + 2, 3, "/bin/hypha", &mut fleet, &mut Counted::default())?.ok_or("nothing was said")?;
    let added = summaries(&setting)?;
    let [eval, load] = added.as_slice() else {
        return Err(format!("two summarising tasks were not added: {added:?}").into());
    };
    assert_eq!(
        (
            eval.author.as_str(),
            eval.area.as_str(),
            eval.priority,
            load.area.as_str()
        ),
        ("hypha", "eval", 3, "load")
    );
    for (task, area) in [(eval, "eval"), (load, "load")] {
        let notice = format!("added {} \"Summarise {area}\": {area} is behind its summary", task.id);
        assert!(said.contains(&notice), "{said}");
    }
    cycle(&setting, NOW + 3, 3, "/bin/hypha", &mut fleet, &mut Counted::default())?;
    assert_eq!(summaries(&setting)?.len(), 2);
    Ok(())
}

#[test]
fn a_project_that_holds_every_id_a_zero_entropy_mints_still_gets_its_summarising_task() -> Result<(), Box<dyn Error>> {
    let setting = project("cycle-tends-fresh")?;
    behind(&setting, "eval")?;
    occupied(&setting, 0)?;
    driven(&setting, NOW, 1, 10)?;
    cycle(
        &setting,
        NOW + 1,
        3,
        "/bin/hypha",
        &mut Fleet::default(),
        &mut Counted::default(),
    )?;
    let added = summaries(&setting)?;
    assert_eq!(
        added.iter().map(|task| task.area.as_str()).collect::<Vec<_>>(),
        ["eval"]
    );
    Ok(())
}

#[test]
fn a_step_of_the_cycle_that_fails_is_said_and_the_cycle_still_starts_the_review_that_is_due()
-> Result<(), Box<dyn Error>> {
    let setting = project("cycle-tends-broken")?;
    behind(&setting, "eval")?;
    occupied(&setting, 3)?;
    let done = Node {
        status: Status::Done,
        ..Node::new("t-0001", Kind::Task, "Parse tables")
    };
    seed(&setting, done, "human")?;
    let finding = Node {
        refs: vec!["src/tables.rs#L1".to_owned()],
        ..Node::new("f-0001", Kind::Finding, "Tables parse")
    };
    seed(&setting, finding, "c")?;
    let site = find(&setting.directory)?;
    write(&site, |ledger| {
        ledger.insert_link(&Link::new("f-0001", Relation::DerivedFrom, "t-0001"))
    })?;
    driven(&setting, NOW, 1, 10)?;
    let mut fleet = Fleet::default();
    let said = cycle(&setting, NOW + 1, 3, "/bin/hypha", &mut fleet, &mut Counted::default())?;
    let notice = "the summary of areas failed: no free id: run the command again [exists]; started a1";
    assert_eq!(said.as_deref(), Some(notice));
    assert_eq!(fleet.started.len(), 1);
    assert_eq!(snapshot(&setting.directory, NOW + 1)?.drive.said, notice);
    Ok(())
}
