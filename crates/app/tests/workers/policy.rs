use std::error::Error;

use hypha_app::{Arguments, Setting, snapshot, work};
use hypha_domain::drive::{ON, YES};
use hypha_domain::relations::Relation;
use hypha_store::{find, write};

use super::deciding::{asked as questioned, driving, roles};
use super::leash::goal_with_task;
use super::obstacles::{below, met, obstacles, on};
use super::reviews::{asked, settled};
use super::{Act, driven, order, tables, worker};
use crate::common::{NOW, project};
use crate::limited::limited;
use crate::mess::messy;

#[test]
fn a_project_asks_the_human_about_a_finding_after_as_many_reviews_as_its_policy_allows() -> Result<(), Box<dyn Error>> {
    for most in [1_usize, 3] {
        let setting = project(&format!("policy-reviews-{most}"))?;
        settled(&setting)?;
        write(&find(&setting.directory)?, |ledger| ledger.set(ON, YES))?;
        let item = format!("reviews={most}");
        limited(&setting, &[item.as_str()])?;
        for _ in 0..most {
            assert_eq!(asked(&setting)?, Vec::<String>::new());
            let hand = worker(&setting, Act::Leaves);
            work(&setting, &order("a"), &hand)?;
            assert_eq!(hand.role.borrow().as_str(), "review");
        }
        let next = worker(&setting, Act::Concludes);
        work(&setting, &order("a"), &next)?;
        assert_eq!(next.role.borrow().as_str(), "work");
        assert_eq!(
            asked(&setting)?,
            [format!(
                "f-0001 finding stated \"Tables parse\" · from t-0001 · {most} reviews left it open"
            )]
        );
    }
    Ok(())
}

#[test]
fn a_project_that_allows_three_decide_runs_decides_three_times_before_the_human_is_asked() -> Result<(), Box<dyn Error>>
{
    let setting = project("policy-decisions")?;
    driving(&setting)?;
    limited(&setting, &["decisions=3"])?;
    questioned(&setting, "all")?;
    for name in ["a", "b", "c"] {
        let (_, hand) = roles(&setting, Act::Defers, name)?;
        assert_eq!(hand.role.borrow().as_str(), "decide", "{name}");
    }
    let fourth = worker(&setting, Act::Leaves);
    work(&setting, &order("d"), &fourth)?;
    assert_eq!(fourth.role.borrow().as_str(), "work");
    let seen = snapshot(&setting.directory, NOW)?;
    let counts: Vec<(usize, usize)> = seen.deciding.iter().map(|asking| (asking.runs, asking.most)).collect();
    assert_eq!(counts, [(3, 3)]);
    Ok(())
}

#[test]
fn a_project_that_allows_no_decide_run_gives_the_human_its_questions_at_once() -> Result<(), Box<dyn Error>> {
    let setting = project("policy-no-decisions")?;
    driving(&setting)?;
    limited(&setting, &["decisions=0"])?;
    questioned(&setting, "all")?;
    let hand = worker(&setting, Act::Leaves);
    work(&setting, &order("a"), &hand)?;
    assert_eq!(hand.role.borrow().as_str(), "work");
    let seen = snapshot(&setting.directory, NOW)?;
    let counts: Vec<(usize, usize)> = seen.deciding.iter().map(|asking| (asking.runs, asking.most)).collect();
    assert_eq!(counts, [(0, 0)]);
    Ok(())
}

#[test]
fn a_project_clears_the_way_after_as_many_runs_and_asks_after_as_many_goals_as_its_policy_says()
-> Result<(), Box<dyn Error>> {
    let setting = project("policy-obstacles")?;
    tables(&setting)?;
    driven(
        &setting,
        Arguments::default()
            .with("command", "agent {brief}")
            .with("start", true),
    )?;
    limited(&setting, &["attempts=1", "obstacles=1"])?;
    let first = work(&setting, &on("t-0001"), &worker(&setting, Act::Leaves))?;
    assert!(first.contains("t-0001 waits on "), "{first}");
    assert!(!first.contains("asks you"), "{first}");
    let goals = obstacles(&setting)?;
    let [goal] = goals.as_slice() else {
        return Err(format!("not one goal clears the way: {goals:?}").into());
    };
    met(&setting, &goal.id)?;
    let second = work(&setting, &on("t-0001"), &worker(&setting, Act::Leaves))?;
    assert!(second.contains("which asks you what should change"), "{second}");
    assert_eq!(obstacles(&setting)?.len(), 1);
    Ok(())
}

#[test]
fn a_project_that_allows_three_attempts_waits_for_the_third_and_keeps_what_the_three_left() -> Result<(), Box<dyn Error>>
{
    let setting = project("policy-attempts")?;
    tables(&setting)?;
    driven(
        &setting,
        Arguments::default()
            .with("command", "agent {brief}")
            .with("start", true),
    )?;
    limited(&setting, &["attempts=3"])?;
    for _ in 0..2 {
        let said = work(&setting, &on("t-0001"), &worker(&setting, Act::Leaves))?;
        assert!(!said.contains("waits on"), "{said}");
    }
    let third = work(&setting, &on("t-0001"), &worker(&setting, Act::Leaves))?;
    assert!(third.contains("t-0001 waits on "), "{third}");
    let goals = obstacles(&setting)?;
    let [goal] = goals.as_slice() else {
        return Err(format!("not one goal clears the way: {goals:?}").into());
    };
    assert_eq!(goal.body.matches("\n- a: ").count(), 3, "{}", goal.body);
    Ok(())
}

fn clearing(setting: &Setting, task: &str) -> Result<String, Box<dyn Error>> {
    let seen = snapshot(&setting.directory, NOW)?;
    let found = seen
        .links
        .iter()
        .find(|link| link.relation == Relation::Blocks && link.target == task && link.source.starts_with("g-"));
    Ok(found
        .map(|link| link.source.clone())
        .ok_or_else(|| format!("no goal clears the way for {task}"))?)
}

#[test]
fn a_project_that_allows_three_obstacles_asks_the_human_only_three_goals_deep() -> Result<(), Box<dyn Error>> {
    let setting = project("policy-deep")?;
    tables(&setting)?;
    driven(
        &setting,
        Arguments::default()
            .with("command", "agent {brief}")
            .with("start", true),
    )?;
    limited(&setting, &["attempts=1", "obstacles=3"])?;
    let mut task = "t-0001".to_owned();
    for part in ["t-0002", "t-0003", "t-0004"] {
        let said = work(&setting, &on(&task), &worker(&setting, Act::Leaves))?;
        assert!(said.contains(&format!("{task} waits on ")), "{said}");
        assert!(!said.contains("asks you"), "{said}");
        below(&setting, part, &clearing(&setting, &task)?)?;
        task = part.to_owned();
    }
    let asked = work(&setting, &on(&task), &worker(&setting, Act::Leaves))?;
    assert!(asked.contains("which asks you what should change"), "{asked}");
    Ok(())
}

#[test]
fn a_project_asks_the_human_at_once_when_it_allows_no_obstacle() -> Result<(), Box<dyn Error>> {
    let setting = project("policy-no-obstacles")?;
    tables(&setting)?;
    driven(
        &setting,
        Arguments::default()
            .with("command", "agent {brief}")
            .with("start", true),
    )?;
    limited(&setting, &["obstacles=0"])?;
    work(&setting, &on("t-0001"), &worker(&setting, Act::Leaves))?;
    let asked = work(&setting, &on("t-0001"), &worker(&setting, Act::Leaves))?;
    assert!(asked.contains("which asks you what should change"), "{asked}");
    assert_eq!(obstacles(&setting)?.len(), 0);
    Ok(())
}

#[test]
fn a_planner_adds_as_many_tasks_in_one_run_as_the_policy_allows_and_its_brief_says_so() -> Result<(), Box<dyn Error>> {
    for (most, refused) in [(1_usize, 3_usize), (4, 0)] {
        let setting = project(&format!("policy-tasks-{most}"))?;
        goal_with_task(&setting)?;
        let item = format!("tasks={most}");
        limited(&setting, &[item.as_str()])?;
        work(&setting, &order("a"), &worker(&setting, Act::Adds))?;
        let planning = worker(&setting, Act::Adds);
        work(&setting, &order("b"), &planning)?;
        assert_eq!(planning.role.borrow().as_str(), "plan");
        let refusals = planning.refused.borrow().clone();
        assert_eq!(refusals.len(), refused, "{refusals:?}");
        if refused > 0 {
            let said = format!("this plan run added {most} tasks, the most one run adds");
            assert!(
                refusals.iter().all(|message| message.starts_with(&said)),
                "{refusals:?}"
            );
        }
        let brief = planning.brief.borrow().clone();
        assert!(
            brief.contains(&format!("can start now, at most {most}; say")),
            "{brief}"
        );
        assert!(
            brief.contains(&format!("Add at most {most} now, the ones that can start")),
            "{brief}"
        );
    }
    Ok(())
}

#[test]
fn a_graph_is_tidied_from_as_many_items_as_the_policy_asks_and_the_brief_names_how_many_nodes_may_change()
-> Result<(), Box<dyn Error>> {
    let setting = project("policy-tidy-at")?;
    messy(&setting)?;
    limited(&setting, &["tidy_at=7"])?;
    let idle = worker(&setting, Act::Tidies);
    let said = work(&setting, &order("a"), &idle)?;
    assert!(said.starts_with("nothing for a to do\n"), "{said}");
    limited(&setting, &["tidy_at=6", "tidied=7"])?;
    let hand = worker(&setting, Act::Tidies);
    work(&setting, &order("b"), &hand)?;
    assert_eq!(hand.role.borrow().as_str(), "tidy");
    let brief = hand.brief.borrow().clone();
    assert!(brief.contains("Change at most 7 nodes in one run"), "{brief}");
    Ok(())
}
