use std::error::Error;

use hypha_app::{Arguments, Setting, snapshot, work};
use hypha_domain::drive::{ON, YES};
use hypha_domain::states::TaskState;
use hypha_store::{find, write};

use super::leash::goal_with_task;
use super::reviews::{asked, lists, settled, unverified};
use super::stuck::on;
use super::{Act, driven, order, tables, worker};
use crate::common::{NOW, project};
use crate::limited::limited;
use crate::mess::messy;

#[test]
fn a_project_leaves_a_finding_unverified_after_as_many_reviews_as_its_policy_allows_and_asks_nobody()
-> Result<(), Box<dyn Error>> {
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
        lists(&setting)?;
        let next = worker(&setting, Act::Concludes);
        work(&setting, &order("a"), &next)?;
        assert_eq!(next.role.borrow().as_str(), "work");
        assert_eq!(asked(&setting)?, Vec::<String>::new());
        let listed = unverified(&setting)?;
        assert!(listed.iter().all(|(_, asking)| !asking), "{listed:?}");
        assert!(
            listed
                .iter()
                .any(|(subject, _)| subject == "f-0001 finding stated \"Tables parse\" · from t-0001"),
            "{listed:?}"
        );
    }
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
fn a_planner_adds_as_many_tasks_as_agents_work_at_once_and_its_brief_asks_for_work_that_runs_side_by_side()
-> Result<(), Box<dyn Error>> {
    let setting = project("policy-tasks-agents")?;
    goal_with_task(&setting)?;
    limited(&setting, &["tasks=1"])?;
    let wide = Arguments::default().with("agents", 4_i64);
    hypha_app::perform(&hypha_app::DRIVE, &hypha_app::Call::new(setting.clone(), NOW, 3, wide))?;
    work(&setting, &order("a"), &worker(&setting, Act::Adds))?;
    let planning = worker(&setting, Act::Adds);
    work(&setting, &order("b"), &planning)?;
    assert_eq!(planning.role.borrow().as_str(), "plan");
    assert_eq!(planning.refused.borrow().len(), 0, "{:?}", planning.refused.borrow());
    let brief = planning.brief.borrow().clone();
    assert!(brief.contains("can start now, at most 4; say"), "{brief}");
    assert!(brief.contains("Add at most 4 now, the ones that can start"), "{brief}");
    assert!(
        brief.contains(
            "4 agents work at once: where the goals hold work that stands alone, keep 4 tasks that can start across \
             them, counting those that run, each on other files or another avenue, so that they run side by side"
        ),
        "{brief}"
    );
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
    limited(&setting, &["tidy_at=6"])?;
    let hand = worker(&setting, Act::Tidies);
    work(&setting, &order("b"), &hand)?;
    assert_eq!(hand.role.borrow().as_str(), "tidy");
    let brief = hand.brief.borrow().clone();
    assert!(brief.contains("Change at most 20 nodes in one run"), "{brief}");
    Ok(())
}
