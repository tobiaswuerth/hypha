use std::collections::BTreeSet;
use std::error::Error;

use hypha_domain::drive::Drive;
use hypha_domain::flow::{Basis, Bound, Edge, Flow, Intervals, Part, Setup, Station, flow, minutes_of};
use hypha_domain::jobs::{YIELDS, yields_of};
use hypha_domain::policy::{KEYS, Key, Policy, USUAL};
use hypha_domain::profiles::{Occasion, PROFILES, Role, fitting, usual};

const INTERVALS: Intervals = Intervals {
    beat_seconds: 3,
    run_beat_milliseconds: 1_000,
    claim_seconds: 900,
};

fn roles() -> Vec<Role> {
    PROFILES.iter().map(usual).collect()
}

fn drawn(policy: &Policy, drive: &Drive, roles: &[Role]) -> Flow {
    flow(&Setup {
        policy,
        drive,
        roles,
        intervals: INTERVALS,
    })
}

fn usually() -> Flow {
    drawn(&USUAL, &Drive::default(), &roles())
}

fn node<'a>(flow: &'a Flow, id: &str) -> Option<&'a Station> {
    flow.nodes.iter().find(|node| node.id == id)
}

fn detail_of(flow: &Flow, id: &str) -> Vec<String> {
    node(flow, id).map_or_else(Vec::new, |node| node.detail.clone())
}

fn limits_of(flow: &Flow, id: &str) -> Vec<Bound> {
    node(flow, id).map_or_else(Vec::new, |node| node.limits.clone())
}

fn edge<'a>(flow: &'a Flow, from: &str, to: &str) -> Option<&'a Edge> {
    flow.edges.iter().find(|edge| edge.from == from && edge.to == to)
}

fn value(limits: &[Bound], key: &str) -> Option<usize> {
    limits.iter().find(|bound| bound.key == key).map(|bound| bound.value)
}

#[test]
fn the_occasions_are_tried_in_the_order_the_job_assigns_them() {
    let flow = usually();
    let mut calls: Vec<&Edge> = flow
        .edges
        .iter()
        .filter(|edge| edge.from.starts_with("state:") && edge.to.starts_with("role:") && edge.order > 0)
        .collect();
    calls.sort_by_key(|edge| edge.order);
    let tried: Vec<(&str, &str)> = calls
        .iter()
        .map(|edge| (edge.from.as_str(), edge.to.as_str()))
        .collect();
    assert_eq!(
        tried,
        [
            ("state:held", "role:work"),
            ("state:heavy", "role:tidy"),
            ("state:unplanned", "role:plan"),
            ("state:ready", "role:work"),
            ("state:unreviewed", "role:review"),
            ("state:news", "role:plan"),
            ("state:messy", "role:tidy"),
        ]
    );
    let orders: Vec<usize> = calls.iter().map(|edge| edge.order).collect();
    assert_eq!(orders, [1, 2, 3, 4, 5, 6, 7]);
    let last = edge(&flow, "state:messy", "rest:rest");
    assert_eq!(last.map(|edge| edge.order), Some(8));
}

#[test]
fn each_state_calls_the_role_that_fits_its_occasion() {
    let flow = usually();
    let fits = [
        ("state:held", Occasion::Task),
        ("state:unreviewed", Occasion::Review),
        ("state:ready", Occasion::Task),
        ("state:messy", Occasion::Tidy),
        ("state:heavy", Occasion::Tidy),
    ];
    for (state, occasion) in fits {
        let to = format!("role:{}", fitting(occasion).name);
        assert!(edge(&flow, state, &to).is_some(), "{state} calls {to}");
    }
    for state in ["state:unplanned", "state:news"] {
        let to = format!("role:{}", fitting(Occasion::Plan).name);
        assert!(edge(&flow, state, &to).is_some(), "{state} calls {to}");
    }
}

#[test]
fn every_edge_joins_two_nodes_and_every_node_has_one_id_and_a_kind_of_its_prefix() {
    let flow = usually();
    let ids: BTreeSet<&str> = flow.nodes.iter().map(|node| node.id.as_str()).collect();
    assert_eq!(ids.len(), flow.nodes.len());
    for edge in &flow.edges {
        assert!(ids.contains(edge.from.as_str()), "{} has no node", edge.from);
        assert!(ids.contains(edge.to.as_str()), "{} has no node", edge.to);
    }
    for node in &flow.nodes {
        assert_eq!(node.id.split(':').next(), Some(node.kind.name()), "{}", node.id);
        assert!(!node.label.is_empty() && !node.detail.is_empty(), "{}", node.id);
    }
    let kinds: BTreeSet<&str> = flow.nodes.iter().map(|node| node.kind.name()).collect();
    assert_eq!(kinds, BTreeSet::from(["action", "effect", "rest", "role", "state"]));
    assert_eq!(
        [Part::State, Part::Role, Part::Action, Part::Effect, Part::Rest].map(Part::name),
        ["state", "role", "action", "effect", "rest"]
    );
}

#[test]
fn every_role_is_a_node_with_what_it_writes_and_what_it_may_call() {
    let flow = usually();
    for profile in &PROFILES {
        let id = format!("role:{}", profile.name);
        let found = node(&flow, &id);
        let found = found.map(|node| (node.label.as_str(), node.detail.first().map(String::as_str)));
        assert_eq!(found, Some((profile.name, Some(profile.summary))), "{id}");
        assert!(
            flow.edges
                .iter()
                .any(|edge| edge.from == id && edge.to.starts_with("effect:")),
            "{id}"
        );
        for action in profile.actions {
            assert!(edge(&flow, &id, &format!("action:{action}")).is_some(), "{id} {action}");
        }
    }
}

#[test]
fn a_role_node_says_when_it_runs_how_its_job_ends_and_which_model_it_has() -> Result<(), Box<dyn Error>> {
    let mut roles = roles();
    let work = roles
        .iter_mut()
        .find(|role| role.profile.name == "work")
        .ok_or("no work role")?;
    work.model = "big".to_owned();
    work.edited = true;
    let drive = Drive {
        model: "small".to_owned(),
        ..Drive::default()
    };
    let flow = drawn(&USUAL, &drive, &roles);
    let detail = detail_of(&flow, "role:work");
    assert!(detail.contains(&"runs when a task is ready".to_owned()), "{detail:?}");
    assert!(detail.contains(&"model: big".to_owned()), "{detail:?}");
    assert!(
        detail.contains(&"a job yields: concluded, dropped, returned, nothing, silent, lost".to_owned()),
        "{detail:?}"
    );
    assert!(
        detail.iter().any(|line| line.starts_with("ends: finished: ")),
        "{detail:?}"
    );
    assert!(
        detail.contains(&"this project edited the role's file".to_owned()),
        "{detail:?}"
    );
    let plan = detail_of(&flow, "role:plan");
    assert!(plan.contains(&"model: small (the project's)".to_owned()), "{plan:?}");
    assert!(!plan.iter().any(|line| line.contains("edited")), "{plan:?}");
    let bare = usually();
    let none = detail_of(&bare, "role:plan");
    assert!(none.contains(&"model: none named".to_owned()), "{none:?}");
    Ok(())
}

#[test]
fn an_edited_role_changes_the_actions_the_flow_shows() {
    let mut roles = roles();
    for role in &mut roles {
        if role.profile.name == "review" {
            role.actions = vec!["show".to_owned(), "hint".to_owned()];
        }
    }
    let flow = drawn(&USUAL, &Drive::default(), &roles);
    assert!(edge(&flow, "role:review", "action:hint").is_some());
    assert!(edge(&flow, "role:review", "action:find").is_none());
    assert!(edge(&flow, "role:plan", "action:find").is_some());
    let shown: Vec<&str> = flow
        .nodes
        .iter()
        .filter(|node| node.kind == Part::Action)
        .map(|node| node.label.as_str())
        .collect();
    assert_eq!(shown, ["show", "find", "add", "update", "conclude", "hint"]);
}

#[test]
fn limits_carry_the_values_of_the_project() {
    let policy = USUAL.with(Key::Reviews, 7).with(Key::Tasks, 9);
    let drive = Drive {
        agents: 4,
        runs: 12,
        check_seconds: 300,
        ..Drive::default()
    };
    let mut roles = roles();
    for role in &mut roles {
        if role.profile.name == "plan" {
            role.minutes = 17;
        }
    }
    let flow = drawn(&policy, &drive, &roles);
    let state = |id: &str| limits_of(&flow, id);
    assert_eq!(value(&state("state:unreviewed"), "reviews"), Some(7));
    assert_eq!(value(&state("state:unplanned"), "plan_seconds"), Some(600));
    assert_eq!(value(&state("role:plan"), "minutes"), Some(17));
    assert_eq!(value(&state("role:work"), "minutes"), Some(5));
    assert_eq!(value(&state("rest:crowded"), "agents"), Some(4));
    assert_eq!(value(&state("rest:paused"), "runs"), Some(12));
    assert_eq!(value(&state("state:check"), "check_seconds"), Some(300));
    let planned = edge(&flow, "role:plan", "effect:task").map(|edge| edge.limits.clone());
    assert_eq!(planned.as_deref().and_then(|limits| value(limits, "tasks")), Some(9));
    let started = edge(&flow, "state:beat", "state:job").map(|edge| edge.limits.clone());
    let started = started.unwrap_or_default();
    assert_eq!(
        (value(&started, "agents"), value(&started, "runs")),
        (Some(4), Some(12))
    );
}

#[test]
fn a_bound_names_its_unit_its_source_its_bounds_and_its_meaning() -> Result<(), Box<dyn Error>> {
    let flow = usually();
    let limits = limits_of(&flow, "state:unreviewed");
    let reviews = limits.first().cloned();
    assert_eq!(
        reviews,
        Some(Bound {
            key: "reviews".to_owned(),
            value: 2,
            unit: "count",
            source: Basis::Policy,
            least: 0,
            most: 10,
            meaning: Key::Reviews.limit().summary.to_owned(),
        })
    );
    let checks = limits_of(&flow, "state:check");
    let seconds = checks.iter().find(|bound| bound.key == "check_seconds");
    assert_eq!(
        seconds.map(|bound| (bound.unit, bound.source, bound.least, bound.most)),
        Some(("seconds", Basis::Drive, 1, 3_600))
    );
    let runs = limits_of(&flow, "rest:paused");
    assert_eq!(
        runs.first().map(|bound| (bound.unit, bound.most)),
        Some(("count", 10_000))
    );
    let first = roles().into_iter().next().ok_or("no role")?;
    let minutes = minutes_of(&first);
    assert_eq!(
        (minutes.unit, minutes.source, minutes.least, minutes.most),
        ("minutes", Basis::Role, 1, 120)
    );
    assert_eq!(
        [Basis::Policy, Basis::Drive, Basis::Role, Basis::Fixed].map(Basis::name),
        ["policy", "drive", "role", "fixed"]
    );
    assert_eq!(
        [Basis::Policy, Basis::Drive, Basis::Role, Basis::Fixed].map(Basis::editable),
        [true, true, true, false]
    );
    Ok(())
}

#[test]
fn every_limit_of_the_policy_bounds_something_in_the_flow() {
    let flow = usually();
    let named: BTreeSet<&str> = flow
        .nodes
        .iter()
        .flat_map(|node| node.limits.iter())
        .chain(flow.edges.iter().flat_map(|edge| edge.limits.iter()))
        .filter(|bound| bound.source == Basis::Policy)
        .map(|bound| bound.key.as_str())
        .collect();
    let all: BTreeSet<&str> = KEYS.iter().map(|key| key.limit().name).collect();
    assert_eq!(named, all);
}

#[test]
fn the_fixed_intervals_and_limits_are_shown_with_their_meaning_and_cannot_be_edited() {
    let flow = usually();
    let fixed: Vec<&Bound> = flow
        .nodes
        .iter()
        .flat_map(|node| node.limits.iter())
        .filter(|bound| bound.source == Basis::Fixed)
        .collect();
    let summary: Vec<(&str, usize, &str)> = fixed
        .iter()
        .map(|bound| (bound.key.as_str(), bound.value, bound.unit))
        .collect();
    assert_eq!(
        summary,
        [
            ("beat", 3, "seconds"),
            ("proof_seconds", 60, "seconds"),
            ("run_beat", 1_000, "milliseconds"),
            ("run_lapse", 30, "seconds"),
            ("run_lost", 90, "seconds"),
            ("claim", 900, "seconds"),
            ("summary_after", 10, "count"),
            ("plan_seconds", 600, "seconds"),
            ("plan_seconds", 600, "seconds"),
            ("idle_seconds", 86_400, "seconds"),
            ("long_seconds", 7_200, "seconds"),
        ]
    );
    for bound in fixed {
        assert_eq!((bound.least, bound.most), (bound.value, bound.value), "{}", bound.key);
        assert!(!bound.source.editable());
        assert_ne!(bound.meaning, "");
    }
}

#[test]
fn every_job_result_belongs_to_a_role_that_can_end_so() {
    let covered: BTreeSet<&str> = PROFILES
        .iter()
        .flat_map(|profile| yields_of(profile.name).iter())
        .map(|each| each.name())
        .collect();
    let all: BTreeSet<&str> = YIELDS.iter().map(|each| each.name()).collect();
    assert_eq!(covered, all);
}
