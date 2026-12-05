use std::error::Error;

use hypha_app::{Arguments, Setting, snapshot, work};
use hypha_domain::drive::{ON, YES};
use hypha_domain::states::TaskState;
use hypha_store::{find, write};

use super::deciding::{asked as questioned, driving, roles};
use super::leash::goal_with_task;
use super::reviews::{asked, settled};
use super::stuck::on;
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
fn a_project_that_allows_three_attempts_gets_a_task_stuck_at_the_third_and_one_that_allows_one_at_the_first()
-> Result<(), Box<dyn Error>> {
    for (attempts, runs) in [(3_usize, 3_usize), (1, 1)] {
        let setting = project(&format!("policy-attempts-{attempts}"))?;
        tables(&setting)?;
        driven(
            &setting,
            Arguments::default()
                .with("command", "agent {brief}")
                .with("start", true),
        )?;
        limited(&setting, &[format!("attempts={attempts}").as_str()])?;
        for ran in 1..=runs {
            let stuck = |setting: &Setting| -> Result<bool, Box<dyn Error>> {
                let seen = snapshot(&setting.directory, NOW)?;
                Ok(matches!(seen.states.get("t-0001"), Some(TaskState::Stuck(_))))
            };
            assert!(!stuck(&setting)?, "{attempts} attempts: stuck before run {ran}");
            work(&setting, &on("t-0001"), &worker(&setting, Act::Leaves))?;
        }
        let seen = snapshot(&setting.directory, NOW)?;
        assert_eq!(seen.states.get("t-0001"), Some(&TaskState::Stuck(runs)));
    }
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
