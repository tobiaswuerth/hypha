mod acts;
mod common;

use std::error::Error;

use acts::{act, added, stored};
use common::{NOW, claim, named, project, seed};
use hypha_app::{ADD, Arguments, Call, NEXT, Setting, Snapshot, UPDATE, snapshot};
use hypha_domain::answers::Code;
use hypha_domain::audit::Trouble;
use hypha_domain::kinds::Kind;
use hypha_domain::relations::Relation;
use hypha_domain::states::TaskState;
use hypha_domain::values::{Link, Node};
use hypha_store::{find, write};

fn list(items: &[&str]) -> Vec<String> {
    items.iter().map(|&item| item.to_owned()).collect()
}

fn human(setting: &Setting) -> Call {
    named(setting, "human", NOW)
}

fn made(setting: &Setting, kind: &str, title: &str, more: Arguments) -> Result<String, Box<dyn Error>> {
    let step = more.with("criterion", "it can be seen");
    added(&human(setting), kind, title, step)
}

fn seen(setting: &Setting) -> Result<Snapshot, Box<dyn Error>> {
    Ok(snapshot(&setting.directory, NOW)?)
}

fn refused(result: Result<String, hypha_domain::answers::Failure>) -> Result<String, Box<dyn Error>> {
    let failure = result.err().ok_or("the link was not refused")?;
    assert_eq!(failure.code, Code::Refused);
    Ok(failure.message.lines().next().unwrap_or_default().to_owned())
}

fn before_update(before: &Snapshot, id: &str) -> Result<i64, Box<dyn Error>> {
    Ok(before
        .nodes
        .iter()
        .find(|node| node.id == id)
        .ok_or("no such node")?
        .updated_at)
}

fn untouched(setting: &Setting, before: &Snapshot) -> Result<(), Box<dyn Error>> {
    let after = seen(setting)?;
    assert_eq!((&after.nodes, &after.links), (&before.nodes, &before.links));
    Ok(())
}

#[test]
fn a_part_of_link_that_a_blocks_link_already_answers_is_refused_with_the_cycle_and_changes_nothing()
-> Result<(), Box<dyn Error>> {
    let setting = project("cycle-update")?;
    let first = made(&setting, "task", "Read the sheets", Arguments::default())?;
    let second = made(
        &setting,
        "task",
        "Merge the cells",
        Arguments::default().with("after", list(&[&first])),
    )?;
    let before = seen(&setting)?;
    let wanted = format!(
        "{second} part_of {first} would close a cycle of waiting, since {first} blocks {second}: a task waits for \
         what blocks it and a whole for its parts, so unlink one of these first, the newest with hypha update \
         {first} --unlink blocks:{second}, or leave the new link out"
    );
    let asked = Arguments::default()
        .with("id", second.as_str())
        .with("link", list(&[&format!("part_of:{first}")]));
    assert_eq!(refused(act(&UPDATE, &human(&setting), asked))?, wanted);
    assert_eq!(stored(&setting, &second)?.updated_at, before_update(&before, &second)?);
    untouched(&setting, &before)
}

#[test]
fn a_refused_add_creates_no_node_whichever_flag_closes_the_cycle() -> Result<(), Box<dyn Error>> {
    let setting = project("cycle-add")?;
    let first = made(&setting, "task", "Read the sheets", Arguments::default())?;
    let second = made(
        &setting,
        "task",
        "Merge the cells",
        Arguments::default().with("after", list(&[&first])),
    )?;
    let before = seen(&setting)?;
    let by_parent_and_after = Arguments::default()
        .with("parent", first.as_str())
        .with("after", list(&[&second]));
    let message = refused(act(
        &ADD,
        &human(&setting),
        by_parent_and_after
            .with("kind", "task")
            .with("title", "Close the loop")
            .with("criterion", "it can be seen"),
    ))?;
    let stored_fix = format!("the newest with hypha update {first} --unlink blocks:{second}, or leave");
    assert!(message.contains(&stored_fix), "{message}");
    untouched(&setting, &before)?;
    let by_blocks = Arguments::default()
        .with("after", list(&[&second]))
        .with("blocks", list(&[&first]));
    let message = refused(act(
        &ADD,
        &human(&setting),
        by_blocks
            .with("kind", "task")
            .with("title", "Wedge it in")
            .with("criterion", "it can be seen"),
    ))?;
    assert!(message.contains("would close a cycle of waiting"), "{message}");
    untouched(&setting, &before)?;
    let by_link = Arguments::default()
        .with("link", list(&[&format!("part_of:{first}")]))
        .with("after", list(&[&second]));
    let message = refused(act(
        &ADD,
        &human(&setting),
        by_link
            .with("kind", "task")
            .with("title", "Link it in")
            .with("criterion", "it can be seen"),
    ))?;
    assert!(message.contains("would close a cycle of waiting"), "{message}");
    untouched(&setting, &before)
}

#[test]
fn a_goal_that_blocks_a_task_that_is_part_of_it_is_refused() -> Result<(), Box<dyn Error>> {
    let setting = project("cycle-goal")?;
    let goal = made(&setting, "goal", "Tables load", Arguments::default())?;
    let task = made(
        &setting,
        "task",
        "Read the sheets",
        Arguments::default().with("parent", goal.as_str()),
    )?;
    let before = seen(&setting)?;
    let asked = Arguments::default()
        .with("id", goal.as_str())
        .with("link", list(&[&format!("blocks:{task}")]));
    let message = refused(act(&UPDATE, &human(&setting), asked))?;
    assert!(
        message.starts_with(&format!(
            "{goal} blocks {task} would close a cycle of waiting, since {task} part_of {goal}:"
        )),
        "{message}"
    );
    untouched(&setting, &before)?;
    let by_add = Arguments::default()
        .with("kind", "task")
        .with("title", "Sheets load")
        .with("criterion", "it can be seen")
        .with("parent", goal.as_str())
        .with("after", list(&[&goal]));
    let message = refused(act(&ADD, &human(&setting), by_add))?;
    assert!(message.contains("would close a cycle of waiting"), "{message}");
    untouched(&setting, &before)
}

#[test]
fn a_long_cycle_through_blocks_a_part_and_a_goal_is_refused() -> Result<(), Box<dyn Error>> {
    let setting = project("cycle-long")?;
    let goal = made(&setting, "goal", "Tables load", Arguments::default())?;
    let first = made(&setting, "task", "Read the sheets", Arguments::default())?;
    let second = made(
        &setting,
        "task",
        "Merge the cells",
        Arguments::default()
            .with("after", list(&[&first]))
            .with("parent", goal.as_str()),
    )?;
    let before = seen(&setting)?;
    let asked = Arguments::default()
        .with("id", goal.as_str())
        .with("link", list(&[&format!("blocks:{first}")]));
    let message = refused(act(&UPDATE, &human(&setting), asked))?;
    assert!(
        message.contains(&format!("since {first} blocks {second}, {second} part_of {goal}:")),
        "{message}"
    );
    untouched(&setting, &before)
}

#[test]
fn a_chain_a_diamond_and_parts_that_block_each_other_in_order_are_still_made() -> Result<(), Box<dyn Error>> {
    let setting = project("cycle-legit")?;
    let goal = made(&setting, "goal", "Tables load", Arguments::default())?;
    let whole = made(
        &setting,
        "task",
        "Load the tables",
        Arguments::default().with("parent", goal.as_str()),
    )?;
    let read = made(
        &setting,
        "task",
        "Read the sheets",
        Arguments::default().with("parent", whole.as_str()),
    )?;
    let merge = made(
        &setting,
        "task",
        "Merge the cells",
        Arguments::default()
            .with("parent", whole.as_str())
            .with("after", list(&[&read])),
    )?;
    let left = made(
        &setting,
        "task",
        "Check the lines",
        Arguments::default().with("after", list(&[&merge])),
    )?;
    let right = made(
        &setting,
        "task",
        "Check the fonts",
        Arguments::default().with("after", list(&[&merge])),
    )?;
    made(
        &setting,
        "task",
        "Report the results",
        Arguments::default().with("after", list(&[&left, &right])),
    )?;
    let states = seen(&setting)?.states;
    assert!(states.values().all(|state| !matches!(state, TaskState::Deadlocked(_))));
    assert_eq!(states.get(&read), Some(&TaskState::Ready));
    Ok(())
}

fn cycle(name: &str) -> Result<(Setting, [String; 3]), Box<dyn Error>> {
    let setting = project(name)?;
    for (id, title) in [
        ("t-0001", "Read the sheets"),
        ("t-0002", "Merge the cells"),
        ("t-0003", "Report"),
    ] {
        seed(&setting, Node::new(id, Kind::Task, title), "human")?;
    }
    seed(&setting, Node::new("g-0001", Kind::Goal, "Tables load"), "human")?;
    let site = find(&setting.directory)?;
    write(&site, |ledger| {
        ledger.insert_link(&Link::new("t-0001", Relation::PartOf, "g-0001"))?;
        ledger.insert_link(&Link::new("t-0002", Relation::PartOf, "g-0001"))?;
        ledger.insert_link(&Link::new("t-0003", Relation::PartOf, "g-0001"))?;
        let next = ledger.newest()? + 1;
        ledger.insert_link(&Link {
            seq: next,
            ..Link::new("t-0001", Relation::Blocks, "t-0002")
        })?;
        ledger.insert_link(&Link {
            seq: next + 1,
            ..Link::new("t-0002", Relation::Blocks, "t-0001")
        })
    })?;
    Ok((setting, ["t-0001".to_owned(), "t-0002".to_owned(), "t-0003".to_owned()]))
}

#[test]
fn the_tasks_of_a_cycle_that_an_older_store_holds_are_deadlocked_and_the_rest_are_not() -> Result<(), Box<dyn Error>> {
    let (setting, [first, second, third]) = cycle("cycle-states")?;
    let states = seen(&setting)?.states;
    assert_eq!(states.get(&first), Some(&TaskState::Deadlocked(vec![second.clone()])));
    assert_eq!(states.get(&second), Some(&TaskState::Deadlocked(vec![first])));
    assert_eq!(states.get(&third), Some(&TaskState::Ready));
    Ok(())
}

#[test]
fn the_planner_agenda_lists_the_cycle_under_deadlock_with_the_command_that_breaks_it() -> Result<(), Box<dyn Error>> {
    let (setting, _) = cycle("cycle-agenda")?;
    claim(&setting, "t-0003", "b", 0, NOW + 900)?;
    let planner = named(&setting, "a", NOW);
    let answer = act(&NEXT, &planner, Arguments::default().with("claim", true))?;
    assert!(
        answer.contains("DEADLOCK   t-0001, t-0002 wait on each other: hypha update t-0002 --unlink blocks:t-0001\n"),
        "{answer}"
    );
    Ok(())
}

#[test]
fn a_project_nobody_drives_shows_the_human_the_cycle_at_once_and_the_command_frees_the_tasks()
-> Result<(), Box<dyn Error>> {
    let (setting, [first, second, _]) = cycle("cycle-needs")?;
    let concerns = seen(&setting)?.concerns;
    let deadlocks: Vec<(&str, &str)> = concerns
        .iter()
        .filter(|concern| concern.trouble == Trouble::Deadlock)
        .map(|concern| (concern.subject.as_str(), concern.command.as_str()))
        .collect();
    assert_eq!(
        deadlocks,
        [(
            "t-0001 \"Read the sheets\", t-0002 \"Merge the cells\" wait on each other",
            "hypha update t-0002 --unlink blocks:t-0001"
        )]
    );
    let asked = Arguments::default()
        .with("id", second.as_str())
        .with("unlink", list(&[&format!("blocks:{first}")]));
    act(&UPDATE, &human(&setting), asked)?;
    let after = seen(&setting)?;
    assert_eq!(after.states.get(&first), Some(&TaskState::Ready));
    assert_eq!(after.states.get(&second), Some(&TaskState::Waits(vec![first])));
    assert!(
        after
            .concerns
            .iter()
            .all(|concern| concern.trouble != Trouble::Deadlock)
    );
    Ok(())
}

struct Dice(u64);

impl Dice {
    fn roll(&mut self, sides: usize) -> usize {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut mixed = self.0;
        mixed = (mixed ^ (mixed >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        mixed = (mixed ^ (mixed >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        mixed ^= mixed >> 31;
        usize::try_from(mixed % u64::try_from(sides).unwrap_or(1)).unwrap_or_default()
    }
}

#[test]
fn random_requests_for_links_through_update_never_leave_a_deadlock() -> Result<(), Box<dyn Error>> {
    for seed_number in 0..4 {
        let setting = project(&format!("cycle-random-{seed_number}"))?;
        let mut ids = Vec::new();
        for (kind, title) in [
            ("goal", "Tables load"),
            ("goal", "Fonts load"),
            ("task", "Read the sheets"),
            ("task", "Merge the cells"),
            ("task", "Check the lines"),
            ("task", "Check the fonts"),
        ] {
            ids.push(made(&setting, kind, title, Arguments::default())?);
        }
        let mut dice = Dice(seed_number);
        let (mut made_links, mut refused_links) = (0, 0);
        for _ in 0..40 {
            let source = ids.get(dice.roll(ids.len())).ok_or("no source")?;
            let target = ids.get(dice.roll(ids.len())).ok_or("no target")?;
            let relation = if dice.roll(2) == 0 { "blocks" } else { "part_of" };
            let asked = Arguments::default()
                .with("id", source.as_str())
                .with("link", list(&[&format!("{relation}:{target}")]));
            match act(&UPDATE, &human(&setting), asked) {
                Ok(_) => made_links += 1,
                Err(failure) => {
                    refused_links += usize::from(failure.message.contains("would close a cycle of waiting"));
                }
            }
            let states = seen(&setting)?.states;
            assert!(states.values().all(|state| !matches!(state, TaskState::Deadlocked(_))));
        }
        assert!(
            made_links > 0 && refused_links > 0,
            "seed {seed_number}: {made_links} {refused_links}"
        );
    }
    Ok(())
}
