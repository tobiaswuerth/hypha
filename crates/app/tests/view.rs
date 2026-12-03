mod acts;
mod common;

use std::error::Error;

use acts::{act, added, stored};
use common::{NOW, claim, named, project, seed};
use hypha_app::{Arguments, CHECKPOINT, Call, MOST_CHANGES, NEXT, SHOW, Setting, detail, perform, snapshot};
use hypha_domain::answers::Code;
use hypha_domain::audit::Trouble;
use hypha_domain::kinds::Kind;
use hypha_domain::relations::Relation;
use hypha_domain::values::{Change, Node, Operation};
use hypha_store::{find, read, write};
use hypha_testkit::fresh;

fn human(setting: &Setting, arguments: Arguments) -> Call {
    Call::new(setting.clone(), NOW, 7, arguments)
}

fn under(goal: &str) -> Arguments {
    Arguments::default()
        .with("parent", goal)
        .with("criterion", "it is done")
}

fn shipped() -> Arguments {
    Arguments::default().with("criterion", "the importer ships")
}

#[test]
fn a_snapshot_of_a_new_project_names_its_store_and_holds_nothing_yet() -> Result<(), Box<dyn Error>> {
    let setting = project("pictured")?;
    let pictured = snapshot(&setting.directory, NOW)?;
    let site = find(&setting.directory)?;
    assert_eq!((pictured.project, pictured.store), (site.project, site.store));
    assert_eq!((pictured.now, pictured.seq), (NOW, 0));
    assert!(pictured.nodes.is_empty() && pictured.links.is_empty() && pictured.agents.is_empty());
    assert!(pictured.checkpoints.is_empty() && pictured.changes.is_empty() && pictured.ready.is_empty());
    assert!(pictured.blocked.is_empty() && pictured.concerns.is_empty() && pictured.planner.is_none());
    Ok(())
}

#[test]
fn a_snapshot_shows_the_graph_the_claims_with_their_last_checkpoint_and_what_needs_the_human()
-> Result<(), Box<dyn Error>> {
    let setting = project("panorama")?;
    let you = human(&setting, Arguments::default());
    let goal = added(&you, "goal", "Ship the importer", shipped())?;
    let last = added(&you, "task", "Load the warehouse", under(&goal))?;
    let first = added(
        &you,
        "task",
        "Parse the tables",
        under(&goal).with("blocks", vec![last.clone()]),
    )?;
    let other = added(&you, "task", "Merge the cells", under(&goal))?;
    let agent = named(&setting, "a", NOW);
    claim(&setting, &other, "a", 0, NOW + 600)?;
    let notes = Arguments::default()
        .with("done", "merged two sheets")
        .with("remaining", "the third");
    act(&CHECKPOINT, &agent, notes)?;
    let finding = added(&you, "finding", "Inserts take most of the time", Arguments::default())?;

    let pictured = snapshot(&setting.directory, NOW)?;
    let mut ids: Vec<&str> = pictured.nodes.iter().map(|node| node.id.as_str()).collect();
    ids.sort_unstable();
    let mut expected = [&goal, &last, &first, &other, &finding].map(String::as_str);
    expected.sort_unstable();
    assert_eq!(ids, expected);
    let blocks = pictured
        .links
        .iter()
        .filter(|link| link.relation == Relation::Blocks)
        .map(|link| (link.source.as_str(), link.target.as_str()));
    assert_eq!(blocks.collect::<Vec<_>>(), [(first.as_str(), last.as_str())]);
    let parts = pictured
        .links
        .iter()
        .filter(|link| link.relation == Relation::PartOf && link.target == goal);
    assert_eq!(parts.count(), 3);
    let agents: Vec<&str> = pictured.agents.iter().map(|agent| agent.name.as_str()).collect();
    assert_eq!(agents, ["a"]);
    let [checkpoint] = pictured.checkpoints.as_slice() else {
        return Err(format!("not one checkpoint: {:?}", pictured.checkpoints).into());
    };
    assert_eq!(
        (
            checkpoint.task.as_str(),
            checkpoint.agent.as_str(),
            checkpoint.done.as_str()
        ),
        (other.as_str(), "a", "merged two sheets")
    );
    assert_eq!(pictured.ready, [first.as_str()]);
    let [blocked] = pictured.blocked.as_slice() else {
        return Err(format!("not one blocked task: {:?}", pictured.blocked).into());
    };
    let blockers: Vec<&str> = blocked.blockers.iter().map(|node| node.id.as_str()).collect();
    assert_eq!(
        (blocked.task.id.as_str(), blockers),
        (last.as_str(), vec![first.as_str()])
    );
    let unproven = pictured
        .concerns
        .iter()
        .any(|concern| concern.trouble == Trouble::Unproven && concern.subject.starts_with(&finding));
    assert!(unproven, "{:?}", pictured.concerns);
    let seqs: Vec<i64> = pictured.changes.iter().map(|change| change.seq).collect();
    assert_eq!(seqs.first(), Some(&pictured.seq));
    assert!(seqs.windows(2).all(|pair| pair.first() > pair.last()), "{seqs:?}");
    assert!(pictured.planner.is_none());
    Ok(())
}

#[test]
fn a_snapshot_lists_the_newest_changes_first_up_to_its_budget() -> Result<(), Box<dyn Error>> {
    let setting = project("chronicle")?;
    seed(&setting, Node::new("t-0001", Kind::Task, "Parse the tables"), "b")?;
    let site = find(&setting.directory)?;
    let change = Change {
        seq: 0,
        at: NOW,
        actor: "b".to_owned(),
        entity: "t-0001".to_owned(),
        operation: Operation::Edit,
        detail: String::new(),
    };
    write(&site, |ledger| {
        for _ in 0..MOST_CHANGES {
            ledger.append(&change)?;
        }
        Ok(())
    })?;
    let pictured = snapshot(&setting.directory, NOW)?;
    assert_eq!(i64::try_from(pictured.changes.len())?, MOST_CHANGES);
    assert_eq!(
        pictured.changes.first().map(|change| change.seq),
        Some(MOST_CHANGES + 1)
    );
    assert_eq!(pictured.changes.last().map(|change| change.seq), Some(2));
    Ok(())
}

#[test]
fn a_snapshot_names_the_agent_who_plans() -> Result<(), Box<dyn Error>> {
    let setting = project("planned")?;
    added(
        &human(&setting, Arguments::default()),
        "goal",
        "Ship the importer",
        shipped(),
    )?;
    act(
        &NEXT,
        &named(&setting, "p", NOW),
        Arguments::default().with("claim", true),
    )?;
    let planner = snapshot(&setting.directory, NOW)?.planner.ok_or("nobody plans")?;
    assert_eq!(planner.owner, "p");
    Ok(())
}

#[test]
fn a_snapshot_and_a_detail_write_nothing() -> Result<(), Box<dyn Error>> {
    let setting = project("untouched")?;
    let task = added(
        &named(&setting, "a", NOW),
        "task",
        "Parse the tables",
        Arguments::default().with("criterion", "tables parse"),
    )?;
    let site = find(&setting.directory)?;
    let before = read(&site, |ledger| Ok((ledger.newest()?, ledger.agents()?)))?;
    let node = stored(&setting, &task)?;
    let pictured = snapshot(&setting.directory, NOW + 60)?;
    detail(&setting.directory, &task, NOW + 60)?;
    assert_eq!(snapshot(&setting.directory, NOW + 60)?, pictured);
    assert_eq!(read(&site, |ledger| Ok((ledger.newest()?, ledger.agents()?)))?, before);
    assert_eq!(stored(&setting, &task)?, node);
    Ok(())
}

#[test]
fn a_folder_without_a_project_has_no_snapshot_and_says_how_to_start_one() -> Result<(), Box<dyn Error>> {
    let folder = fresh!("unplanted")?;
    let failure = snapshot(&folder, NOW).err().ok_or("a snapshot of no project")?;
    assert_eq!(failure.code, Code::Missing);
    assert!(failure.message.ends_with("run hypha init in the project's folder"));
    Ok(())
}

#[test]
fn the_detail_of_a_node_is_what_show_answers_with_its_provenance() -> Result<(), Box<dyn Error>> {
    let setting = project("detailed")?;
    let you = human(&setting, Arguments::default());
    let task = added(
        &you,
        "task",
        "Profile the importer",
        Arguments::default().with("criterion", "a profile exists"),
    )?;
    let finding = added(
        &you,
        "finding",
        "Inserts take most of the time",
        Arguments::default().with("from", vec![task.clone()]),
    )?;
    let asked = Arguments::default()
        .with("id", finding.as_str())
        .with("provenance", true);
    let shown = perform(&SHOW, &human(&setting, asked))?;
    assert_eq!(detail(&setting.directory, &finding, NOW)?, shown);
    assert!(shown.contains(&task), "{shown}");
    Ok(())
}

#[test]
fn the_detail_of_an_unknown_node_says_how_to_find_one() -> Result<(), Box<dyn Error>> {
    let setting = project("unknown")?;
    let failure = detail(&setting.directory, "t-zzzz", NOW)
        .err()
        .ok_or("an unknown node was shown")?;
    assert_eq!(
        (failure.code, failure.message.as_str()),
        (Code::Missing, "no node t-zzzz: find its id with hypha find")
    );
    Ok(())
}
