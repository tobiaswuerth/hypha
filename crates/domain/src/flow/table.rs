use crate::limits::{Fixed, IDLE_SECONDS, LONG_SECONDS, PLAN_SECONDS, PROOF_SECONDS, SUMMARY_AFTER};
use crate::policy::Key;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Gauge {
    Policy(Key),
    Fixed(Fixed),
    Agents,
    Runs,
    Check,
    Beat,
    RunBeat,
    Lapse,
    Reclaim,
    Claim,
}

#[derive(Debug, Clone, Copy)]
pub struct Place {
    pub id: &'static str,
    pub label: &'static str,
    pub lines: &'static [&'static str],
    pub gauges: &'static [Gauge],
}

macro_rules! place {
    ($id:expr, $label:expr, $lines:expr, $gauges:expr $(,)?) => {
        Place {
            id: $id,
            label: $label,
            lines: $lines,
            gauges: $gauges,
        }
    };
}

pub const STATES: &[Place] = &[
    place!(
        "state:beat",
        "Scheduler beat",
        &[
            "hypha serve looks at every project it lists, each beat",
            "it starts agents only for a project that is driven",
        ],
        &[Gauge::Beat],
    ),
    place!(
        "state:check",
        "Goal check",
        &[
            "a goal with a check runs its command when it is due",
            "a pass marks the goal met, a failure is news for the planner",
        ],
        &[Gauge::Fixed(PROOF_SECONDS), Gauge::Check],
    ),
    place!(
        "state:job",
        "A job starts",
        &[
            "hypha work a<N> assigns the job from the state of the graph, then starts the agent's command",
            "while it runs, the job beats: it renews the agent's claims and asks whether stop was called",
            "a run whose beat lapsed is reclaimed by the scheduler: it ends as lost and its tasks are released",
        ],
        &[Gauge::RunBeat, Gauge::Lapse, Gauge::Reclaim, Gauge::Claim],
    ),
    place!(
        "state:held",
        "A task is named or held",
        &["the order names a task, or the agent already holds a live claim"],
        &[],
    ),
    place!(
        "state:unreviewed",
        "A finding awaits review",
        &[
            "a finding of a settled task is not verified yet, and the task serves an open goal, a later one or none",
            "no review run of its task is live and fewer finished runs than the policy allows left it open: it stays unverified \
             then, and Needs you does not list it while the project is driven",
        ],
        &[Gauge::Policy(Key::Reviews)],
    ),
    place!(
        "state:heavy",
        "The graph is a heavy mess",
        &[
            "at least twice the policy's count of items to tidy, an area at least twice the summary threshold behind its summary, or the policy's overview runs since the summary of the whole project",
            "the graph changed since the last tidy run and no tidy run is live: a tidy run may start beside the other runs, and takes one free agent",
        ],
        &[Gauge::Policy(Key::TidyAt), Gauge::Fixed(SUMMARY_AFTER)],
    ),
    place!(
        "state:unplanned",
        "A goal has no open task",
        &[
            "an open goal has no open task, or all its tasks are settled: the planner plans it, or checks it against its criterion",
            "the planning turn is free: the planner's lease is free, its own or expired with news",
            "tried before a ready task, so a goal is planned while tasks are ready; with no task ready, after the reviews, \
             so that a goal is checked on verified findings",
        ],
        &[Gauge::Fixed(PLAN_SECONDS)],
    ),
    place!(
        "state:ready",
        "A task is ready",
        &[
            "an open task that nothing blocks, ranked best first",
            "tried before a review, so that ready work takes the agents first when they are fewer than what is due",
        ],
        &[],
    ),
    place!(
        "state:stuck",
        "A task is stuck",
        &[
            "runs of the task ended without a result as often as the policy's attempts, since the task last changed",
            "no worker gets it until a planning round changes it: splits it, edits it, changes its status or links a new blocker",
        ],
        &[Gauge::Policy(Key::Attempts)],
    ),
    place!(
        "state:news",
        "News since the last planning round",
        &[
            "a goal is open, and nothing is ready or an agent is free beyond the ready tasks and reviews",
            "the last round added work, or since it a goal, question, decision (also your answer to a question) or hint \
             was added, a task was handed back, a check failed or the tasks of a goal all settled",
            "a finding counts as news too, unless the last round added nothing",
        ],
        &[Gauge::Fixed(PLAN_SECONDS)],
    ),
    place!(
        "state:messy",
        "The graph is messy",
        &[
            "nothing else is due for the agent, no tidy run is live and the graph changed since the last tidy run",
            "duplicate findings, moot tasks, contradictions, nodes marked for review and areas behind their summary add up to the policy's count",
        ],
        &[Gauge::Policy(Key::TidyAt)],
    ),
];

pub const RESTS: &[Place] = &[
    place!(
        "rest:rest",
        "Nothing is due",
        &["the job ends at once and no agent's command starts"],
        &[],
    ),
    place!(
        "rest:paused",
        "Paused",
        &["the runs of this start are spent while work is left: Start gives a fresh count"],
        &[Gauge::Runs],
    ),
    place!(
        "rest:silenced",
        "Stopped",
        &[
            "the last runs ended without one call to Hypha, so the command or its brief is wrong: Start again once fixed",
        ],
        &[Gauge::Policy(Key::Silent)],
    ),
    place!(
        "rest:crowded",
        "Every agent is busy",
        &["work is due, and the agents at once are all running"],
        &[Gauge::Agents],
    ),
    place!(
        "rest:human",
        "Waits for you",
        &[
            "nothing is ready and no planning is due: Needs you lists what only you can answer",
            "an open task untouched for the idle time, or a claim held past the long time, is called out",
        ],
        &[Gauge::Fixed(IDLE_SECONDS), Gauge::Fixed(LONG_SECONDS)],
    ),
];

pub const EFFECTS: &[Place] = &[
    place!("effect:finding", "Finding", &["a fact with its evidence"], &[]),
    place!("effect:task", "Task", &["a step with a criterion"], &[]),
    place!(
        "effect:summary",
        "Summary",
        &["a digest of an area, which replaces the one before it"],
        &[],
    ),
    place!(
        "effect:goal",
        "Goal",
        &["a target, or what a blocked task waits on"],
        &[]
    ),
    place!(
        "effect:question",
        "Question",
        &["a question to you, listed in Needs you at once"],
        &[]
    ),
    place!(
        "effect:decision",
        "Decision",
        &["a choice that answers a question: yours, or one a planner records from your answer"],
        &[],
    ),
    place!(
        "effect:status",
        "Status change",
        &["a task done or handed back, a goal met, a finding verified or retracted, a node dropped"],
        &[],
    ),
];
