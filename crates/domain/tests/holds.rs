use hypha_domain::planning::{PLAN, Turn};
use hypha_domain::schedule::{Hold, MOST_HELD, QuietRuns, holding, holds, planning_hold, still};
use hypha_domain::states::TaskState;
use hypha_domain::values::Lease;

fn list(items: &[&str]) -> Vec<String> {
    items.iter().map(|name| (*name).to_owned()).collect()
}

fn hold(said: &str, passing: bool) -> Hold {
    Hold {
        said: said.to_owned(),
        passing,
    }
}

fn texts(holds: &[Hold]) -> Vec<String> {
    holds.iter().map(|hold| hold.said.clone()).collect()
}

#[test]
fn a_scheduler_that_waits_says_what_holds_the_open_goals() {
    assert_eq!(
        still(0, &[]),
        "no goal is open: add the next one in the view, or with hypha add goal"
    );
    assert_eq!(
        still(
            2,
            &[
                hold("t-0002 is held by a1", true),
                hold("t-0001 is later", false),
                hold("planning has nothing new since its last round", false)
            ]
        ),
        "waits for you: t-0002 is held by a1, t-0001 is later, planning has nothing new since its last round. Answer \
         what the view lists under Needs you, give a hint, or press Start to plan anew"
    );
    assert_eq!(
        still(
            1,
            &[hold("t-0002 is held by a1", true), hold("planning is held by a2", true)]
        ),
        "waits on work in progress, with nothing for you to do: t-0002 is held by a1, planning is held by a2"
    );
    assert_eq!(
        still(2, &[]),
        "waits, though nothing holds the open goals: that is a fault of Hypha, not of your project. Report it with \
         the output of hypha status"
    );
}

#[test]
fn a_task_that_is_not_ready_says_what_holds_it_and_whether_it_passes_by_itself() {
    let held = |state: &TaskState| holds("t-0001", state, &QuietRuns::new());
    let said = |state: &TaskState| held(state).map(|hold| hold.said);
    let passing = |state: &TaskState| held(state).is_some_and(|hold| hold.passing);
    assert_eq!(
        said(&TaskState::Running("a1".to_owned())).as_deref(),
        Some("t-0001 is held by a1")
    );
    assert!(passing(&TaskState::Running("a1".to_owned())));
    assert_eq!(
        said(&TaskState::Waits(list(&["t-0002", "g-0003"]))).as_deref(),
        Some("t-0001 waits on t-0002 and g-0003")
    );
    assert!(passing(&TaskState::Waits(list(&["t-0002", "g-0003"]))));
    assert!(!passing(&TaskState::Waits(list(&["t-0002", "q-0004"]))));
    assert_eq!(
        said(&TaskState::Deadlocked(list(&["t-0002", "g-0003"]))).as_deref(),
        Some("t-0001 is deadlocked with t-0002 and g-0003")
    );
    assert_eq!(
        said(&TaskState::Stuck(2)).as_deref(),
        Some("t-0001 is stuck after 2 runs without a result: a planner splits, changes or drops it, or you do")
    );
    assert_eq!(
        said(&TaskState::Planning).as_deref(),
        Some("t-0001 waits for a planner to split it")
    );
    assert_eq!(said(&TaskState::Moot).as_deref(), Some("t-0001 is moot"));
    assert_eq!(said(&TaskState::Later).as_deref(), Some("t-0001 is later"));
    for state in [
        TaskState::Deadlocked(list(&["t-0002"])),
        TaskState::Stuck(2),
        TaskState::Planning,
        TaskState::Moot,
        TaskState::Later,
    ] {
        assert!(!passing(&state), "{state:?}");
    }
    for state in [
        TaskState::Ready,
        TaskState::Review(1),
        TaskState::Done,
        TaskState::Dropped,
    ] {
        assert_eq!(said(&state), None, "{state:?}");
    }
}

#[test]
fn the_planning_turn_is_named_when_it_holds_the_scheduler_back_with_no_countdown() {
    let lease = Lease {
        name: PLAN.to_owned(),
        owner: "a1".to_owned(),
        until: 700,
        seq: 3,
    };
    assert_eq!(
        planning_hold(&Turn::Busy(lease.clone()), &QuietRuns::new()),
        Some(hold("planning is held by a1", true))
    );
    assert_eq!(
        planning_hold(&Turn::Idle(lease.clone()), &QuietRuns::new()),
        Some(hold("planning has nothing new since its last round", false))
    );
    assert_eq!(planning_hold(&Turn::Plan(lease), &QuietRuns::new()), None);
}

#[test]
fn a_planning_turn_the_human_holds_waits_for_the_human_and_says_how_to_give_it_back() {
    let lease = Lease {
        name: PLAN.to_owned(),
        owner: "human".to_owned(),
        until: 700,
        seq: 3,
    };
    assert_eq!(
        planning_hold(&Turn::Busy(lease), &QuietRuns::new()),
        Some(hold(
            "planning is held by human, who plans by hand: HYPHA_AGENT=human hypha conclude gives it back",
            false
        ))
    );
}

#[test]
fn only_the_first_tasks_are_named_and_the_planning_turn_comes_last() {
    let tasks = vec![
        hold("t-1 is held by a1", true),
        hold("t-2 is held by a2", true),
        hold("t-3 is held by a3", true),
        hold("t-4 is held by a4", true),
        hold("t-5 is later", false),
    ];
    assert_eq!(MOST_HELD, 3);
    let held = holding(tasks, Some(hold("planning is held by a6", true)));
    assert_eq!(
        texts(&held),
        list(&[
            "t-1 is held by a1",
            "t-2 is held by a2",
            "t-3 is held by a3",
            "and 2 more",
            "planning is held by a6"
        ])
    );
    assert_eq!(
        held.get(3),
        Some(&hold("and 2 more", false)),
        "one of the two left out is later"
    );
    let passing = holding(vec![hold("t-1 is held by a1", true); 4], None);
    assert_eq!(passing.get(3), Some(&hold("and 1 more", true)));
    assert_eq!(
        holding(vec![hold("t-1 is later", false)], None),
        vec![hold("t-1 is later", false)]
    );
}

#[test]
fn a_task_or_the_planning_turn_held_by_a_run_gone_quiet_says_that_hypha_takes_it_back() {
    let quiet = QuietRuns::from(["a4".to_owned()]);
    assert_eq!(
        holds("t-gyzr", &TaskState::Running("a4".to_owned()), &quiet),
        Some(hold(
            "t-gyzr is held by a4, whose run went quiet: Hypha takes it back about 90 s after its last beat",
            true
        ))
    );
    assert_eq!(
        holds("t-gyzr", &TaskState::Running("a5".to_owned()), &quiet).map(|hold| hold.said),
        Some("t-gyzr is held by a5".to_owned())
    );
    let lease = Lease {
        name: PLAN.to_owned(),
        owner: "a4".to_owned(),
        until: 700,
        seq: 3,
    };
    assert_eq!(
        planning_hold(&Turn::Busy(lease), &quiet),
        Some(hold(
            "planning is held by a4, whose run went quiet: Hypha takes it back about 90 s after its last beat",
            true
        ))
    );
}
