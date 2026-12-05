use std::error::Error;

use hypha_app::{Counted, Setting, cycle, snapshot};
use hypha_domain::kinds::Kind;
use hypha_domain::summaries::BEHIND_NODES;
use hypha_domain::values::Node;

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

#[test]
fn a_driven_project_adds_once_the_task_that_summarises_an_area_far_behind_its_summary() -> Result<(), Box<dyn Error>> {
    let setting = project("cycle-tends")?;
    for area in ["eval", "load"] {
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
            seed(&setting, found, "a")?;
        }
    }
    let mut fleet = Fleet::default();
    assert_eq!(
        cycle(&setting, NOW + 1, "/bin/hypha", &mut fleet, &mut Counted::default())?,
        None,
        "nobody drives it"
    );
    assert_eq!(summaries(&setting)?, []);
    driven(&setting, NOW, 1, 10)?;
    let said =
        cycle(&setting, NOW + 2, "/bin/hypha", &mut fleet, &mut Counted::default())?.ok_or("nothing was said")?;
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
    cycle(&setting, NOW + 3, "/bin/hypha", &mut fleet, &mut Counted::default())?;
    assert_eq!(summaries(&setting)?.len(), 2);
    Ok(())
}
