use crate::policy::Key;

use super::table::Gauge;

#[derive(Debug, Clone, Copy)]
pub struct Lane {
    pub from: &'static str,
    pub to: &'static str,
    pub label: &'static str,
    pub order: usize,
    pub gauges: &'static [Gauge],
}

macro_rules! lane {
    ($from:expr, $to:expr, $label:expr, $order:expr, $gauges:expr $(,)?) => {
        Lane {
            from: $from,
            to: $to,
            label: $label,
            order: $order,
            gauges: $gauges,
        }
    };
}

const NONE: &[Gauge] = &[];
const PLANS: &[Gauge] = &[Gauge::Policy(Key::PlanSeconds)];
const TASKS: &[Gauge] = &[Gauge::Policy(Key::Tasks)];
const TIDIED: &[Gauge] = &[Gauge::Policy(Key::Tidied)];
const REVIEWS: &[Gauge] = &[Gauge::Policy(Key::Reviews)];
const DECISIONS: &[Gauge] = &[Gauge::Policy(Key::Decisions)];
const ATTEMPTS: &[Gauge] = &[Gauge::Policy(Key::Attempts)];

pub const LADDER: &[Lane] = &[
    lane!(
        "state:job",
        "state:held",
        "assigns the job: tries these in order",
        0,
        NONE,
    ),
    lane!("state:held", "state:unreviewed", "otherwise", 1, NONE),
    lane!("state:unreviewed", "state:asked", "otherwise", 2, NONE),
    lane!("state:asked", "state:unplanned", "otherwise", 3, NONE),
    lane!("state:unplanned", "state:ready", "otherwise", 5, NONE),
    lane!("state:ready", "state:news", "otherwise", 6, NONE),
    lane!("state:news", "state:messy", "otherwise", 8, NONE),
    lane!("state:messy", "rest:rest", "otherwise: nothing is due", 10, NONE),
];

pub const CALLS: &[Lane] = &[
    lane!("state:held", "role:work", "continues that task", 1, NONE),
    lane!(
        "state:unreviewed",
        "role:review",
        "checks the findings of the settled task, or a node marked for review",
        2,
        REVIEWS,
    ),
    lane!(
        "state:asked",
        "role:decide",
        "answers the question, or turns your answer into work",
        3,
        DECISIONS,
    ),
    lane!(
        "state:unplanned",
        "role:rethink",
        "every task of a goal is settled: checks the goal",
        4,
        PLANS,
    ),
    lane!(
        "state:unplanned",
        "role:plan",
        "a goal has no open task: plans the next steps",
        5,
        PLANS,
    ),
    lane!("state:ready", "role:work", "claims the best ready task", 6, NONE),
    lane!(
        "state:news",
        "role:rethink",
        "every task of a goal is settled: checks the goal",
        7,
        PLANS,
    ),
    lane!(
        "state:news",
        "role:plan",
        "takes the planning lease and plans on from the news",
        8,
        PLANS,
    ),
    lane!(
        "state:messy",
        "role:tidy",
        "tidies the items it lists",
        9,
        &[Gauge::Policy(Key::TidyAt)],
    ),
];

pub const SCHEDULER: &[Lane] = &[
    lane!(
        "state:beat",
        "state:job",
        "work is due and an agent is free",
        0,
        &[Gauge::Agents, Gauge::Runs],
    ),
    lane!("state:beat", "state:check", "runs the checks that are due", 0, NONE),
    lane!(
        "state:beat",
        "effect:task",
        "an area gained nodes behind its summary: adds a summary task",
        0,
        &[Gauge::Policy(Key::SummaryAfter)],
    ),
    lane!(
        "state:beat",
        "rest:paused",
        "work is due and the runs of this start are spent",
        0,
        &[Gauge::Runs],
    ),
    lane!(
        "state:beat",
        "rest:silenced",
        "the last runs never called Hypha",
        0,
        &[Gauge::Policy(Key::Silent)],
    ),
    lane!(
        "state:beat",
        "rest:crowded",
        "work is due and every agent is busy",
        0,
        &[Gauge::Agents],
    ),
    lane!(
        "state:beat",
        "rest:human",
        "nothing is ready and no planning is due",
        0,
        NONE,
    ),
    lane!(
        "state:check",
        "effect:status",
        "the check passed: the goal is met",
        0,
        &[Gauge::Policy(Key::ProofSeconds), Gauge::Check],
    ),
];

pub const WRITES: &[Lane] = &[
    lane!(
        "role:work",
        "effect:finding",
        "finished: a finding with its evidence",
        0,
        NONE,
    ),
    lane!(
        "role:work",
        "effect:status",
        "the task is done, dropped or handed back",
        0,
        NONE,
    ),
    lane!(
        "role:work",
        "effect:goal",
        "blocked: a goal that the task waits on",
        0,
        NONE,
    ),
    lane!(
        "role:work",
        "state:stuck",
        "the runs that left no result add up to the attempts",
        0,
        ATTEMPTS,
    ),
    lane!(
        "state:stuck",
        "state:news",
        "the planner reads it in its agenda: splits it, takes another approach, parks it or drops it",
        0,
        NONE,
    ),
    lane!(
        "state:stuck",
        "rest:human",
        "a planning round left it as it was: asks you",
        0,
        NONE,
    ),
    lane!(
        "role:plan",
        "effect:task",
        "the next steps, each with a criterion",
        0,
        TASKS,
    ),
    lane!("role:plan", "effect:question", "cannot plan: asks you", 0, NONE),
    lane!(
        "role:plan",
        "effect:status",
        "parks a task as later, or takes one up",
        0,
        NONE,
    ),
    lane!("role:rethink", "effect:status", "marks a reached goal met", 0, NONE),
    lane!(
        "role:rethink",
        "effect:task",
        "other ways to reach a goal that is not",
        0,
        TASKS,
    ),
    lane!("role:rethink", "effect:question", "cannot tell: asks you", 0, NONE),
    lane!(
        "role:review",
        "effect:status",
        "verifies a finding, or retracts it",
        0,
        NONE,
    ),
    lane!("role:decide", "effect:decision", "records the choice", 0, NONE),
    lane!(
        "role:decide",
        "effect:task",
        "the work that follows from the decision",
        0,
        TASKS,
    ),
    lane!(
        "role:decide",
        "effect:goal",
        "what must hold before a waiting task can go on",
        0,
        NONE,
    ),
    lane!(
        "role:decide",
        "effect:question",
        "leaves it to you when only you can answer",
        0,
        NONE,
    ),
    lane!(
        "role:tidy",
        "effect:finding",
        "merges duplicates into one finding",
        0,
        TIDIED,
    ),
    lane!(
        "role:tidy",
        "effect:status",
        "drops moot tasks, retracts what the evidence does not hold",
        0,
        TIDIED,
    ),
];

pub const FEEDS: &[Lane] = &[
    lane!(
        "effect:finding",
        "state:unreviewed",
        "a finding of a settled task",
        0,
        REVIEWS,
    ),
    lane!(
        "effect:finding",
        "state:messy",
        "a duplicate or a contradiction",
        0,
        NONE,
    ),
    lane!("effect:finding", "state:news", "a new finding", 0, NONE),
    lane!(
        "effect:finding",
        "rest:human",
        "no review verified it: asks you",
        0,
        REVIEWS,
    ),
    lane!(
        "effect:task",
        "state:ready",
        "an open task that nothing blocks",
        0,
        NONE,
    ),
    lane!("effect:goal", "state:unplanned", "a goal without an open task", 0, NONE),
    lane!("effect:goal", "state:news", "a new goal", 0, NONE),
    lane!(
        "effect:question",
        "state:asked",
        "a question to you or to all",
        0,
        DECISIONS,
    ),
    lane!(
        "effect:question",
        "rest:human",
        "the decide runs left it open: asks you",
        0,
        DECISIONS,
    ),
    lane!("effect:question", "state:news", "a new question", 0, NONE),
    lane!(
        "effect:decision",
        "state:ready",
        "frees the tasks that waited on the question",
        0,
        NONE,
    ),
    lane!("effect:decision", "state:news", "a new decision", 0, NONE),
    lane!(
        "effect:status",
        "state:unplanned",
        "the last task of a goal is settled",
        0,
        NONE,
    ),
    lane!(
        "effect:status",
        "state:messy",
        "a goal that is met makes its open tasks moot",
        0,
        NONE,
    ),
    lane!(
        "effect:status",
        "state:ready",
        "a settled task frees the tasks that waited on it",
        0,
        NONE,
    ),
];
