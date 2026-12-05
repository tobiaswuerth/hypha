use crate::drive::{AGENTS, CHECK_SECONDS, Drive, MOST_AGENTS, MOST_CHECK_SECONDS, MOST_RUNS, RUNS};
use crate::jobs::yields_of;
use crate::policy::Policy;
use crate::profiles::{MOST_MINUTES, Role};
use crate::render::runs::{LOST_AFTER_SECONDS, RUN_SECONDS};

mod lanes;
mod table;

use lanes::{CALLS, FEEDS, LADDER, Lane, SCHEDULER, WRITES};
use table::{EFFECTS, Gauge, Place, RESTS, STATES};

pub const MINUTES: &str = "minutes";
pub const BEAT: &str = "beat";
pub const RUN_BEAT: &str = "run_beat";
pub const RUN_LAPSE: &str = "run_lapse";
pub const RUN_LOST: &str = "run_lost";
pub const CLAIM: &str = "claim";
pub const ROLE_ID: &str = "role:";
pub const ACTION_ID: &str = "action:";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Part {
    State,
    Role,
    Action,
    Effect,
    Rest,
}

impl Part {
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::State => "state",
            Self::Role => "role",
            Self::Action => "action",
            Self::Effect => "effect",
            Self::Rest => "rest",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Basis {
    Policy,
    Drive,
    Role,
    Fixed,
}

impl Basis {
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Policy => "policy",
            Self::Drive => "drive",
            Self::Role => "role",
            Self::Fixed => "fixed",
        }
    }

    #[must_use]
    pub const fn editable(self) -> bool {
        !matches!(self, Self::Fixed)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Bound {
    pub key: String,
    pub value: usize,
    pub unit: &'static str,
    pub source: Basis,
    pub least: usize,
    pub most: usize,
    pub meaning: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Station {
    pub kind: Part,
    pub id: String,
    pub label: String,
    pub detail: Vec<String>,
    pub limits: Vec<Bound>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Edge {
    pub from: String,
    pub to: String,
    pub label: String,
    pub order: usize,
    pub limits: Vec<Bound>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Flow {
    pub nodes: Vec<Station>,
    pub edges: Vec<Edge>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Intervals {
    pub beat_seconds: usize,
    pub run_beat_milliseconds: usize,
    pub claim_seconds: usize,
}

#[derive(Debug, Clone, Copy)]
pub struct Setup<'a> {
    pub policy: &'a Policy,
    pub drive: &'a Drive,
    pub roles: &'a [Role],
    pub intervals: Intervals,
}

fn fixed(key: &str, value: usize, unit: &'static str, meaning: &str) -> Bound {
    Bound {
        key: key.to_owned(),
        value,
        unit,
        source: Basis::Fixed,
        least: value,
        most: value,
        meaning: meaning.to_owned(),
    }
}

fn driven(key: &str, value: usize, most: usize, meaning: &str) -> Bound {
    Bound {
        key: key.to_owned(),
        value,
        unit: "count",
        source: Basis::Drive,
        least: 1,
        most,
        meaning: meaning.to_owned(),
    }
}

#[must_use]
pub fn minutes_of(role: &Role) -> Bound {
    Bound {
        key: MINUTES.to_owned(),
        value: usize::try_from(role.minutes).unwrap_or(usize::MAX),
        unit: MINUTES,
        source: Basis::Role,
        least: 1,
        most: usize::try_from(MOST_MINUTES).unwrap_or(usize::MAX),
        meaning: "minutes a run of this role has before Hypha ends its command".to_owned(),
    }
}

fn bound(gauge: Gauge, setup: &Setup<'_>) -> Bound {
    let Setup {
        policy,
        drive,
        intervals,
        ..
    } = *setup;
    match gauge {
        Gauge::Policy(key) => {
            let limit = key.limit();
            Bound {
                key: limit.name.to_owned(),
                value: policy.get(key),
                unit: limit.unit.name(),
                source: Basis::Policy,
                least: limit.least,
                most: limit.most,
                meaning: limit.summary.to_owned(),
            }
        }
        Gauge::Fixed(limit) => fixed(limit.name, limit.value, limit.unit.name(), limit.meaning),
        Gauge::Agents => driven(AGENTS, drive.agents, MOST_AGENTS, "agents that work at once"),
        Gauge::Runs => driven(
            RUNS,
            drive.runs,
            MOST_RUNS,
            "runs one start may spend before the scheduler pauses",
        ),
        Gauge::Check => Bound {
            unit: "seconds",
            ..driven(
                CHECK_SECONDS,
                drive.check_seconds,
                MOST_CHECK_SECONDS,
                "time a goal's check may run before Hypha ends it",
            )
        },
        Gauge::Beat => fixed(
            BEAT,
            intervals.beat_seconds,
            "seconds",
            "time between two looks of the scheduler at the projects, set when hypha serve starts with --every; 0 when \
             no scheduler runs",
        ),
        Gauge::RunBeat => fixed(
            RUN_BEAT,
            intervals.run_beat_milliseconds,
            "milliseconds",
            "time between two looks of a job at its agent's command: it renews the claims, asks whether stop was \
             called and checks the minutes",
        ),
        Gauge::Lapse => fixed(
            RUN_LAPSE,
            usize::try_from(RUN_SECONDS).unwrap_or(usize::MAX),
            "seconds",
            "time a run stays listed after its last beat",
        ),
        Gauge::Reclaim => fixed(
            RUN_LOST,
            usize::try_from(RUN_SECONDS.saturating_add(LOST_AFTER_SECONDS)).unwrap_or(usize::MAX),
            "seconds",
            "time after a run's last beat that the scheduler reclaims it: the run ends as lost and its tasks are released",
        ),
        Gauge::Claim => fixed(
            CLAIM,
            intervals.claim_seconds,
            "seconds",
            "time an agent's claim lasts after its last call",
        ),
    }
}

fn bounds(gauges: &[Gauge], setup: &Setup<'_>) -> Vec<Bound> {
    gauges.iter().map(|gauge| bound(*gauge, setup)).collect()
}

fn placed(kind: Part, place: &Place, setup: &Setup<'_>) -> Station {
    Station {
        kind,
        id: place.id.to_owned(),
        label: place.label.to_owned(),
        detail: place.lines.iter().map(|line| (*line).to_owned()).collect(),
        limits: bounds(place.gauges, setup),
    }
}

fn linked(link: &Lane, setup: &Setup<'_>) -> Edge {
    Edge {
        from: link.from.to_owned(),
        to: link.to.to_owned(),
        label: link.label.to_owned(),
        order: link.order,
        limits: bounds(link.gauges, setup),
    }
}

fn model_line(role: &Role, drive: &Drive) -> String {
    let (model, whose) = if role.model.trim().is_empty() {
        (drive.model.trim(), " (the project's)")
    } else {
        (role.model.trim(), "")
    };
    if model.is_empty() {
        return "model: none named".to_owned();
    }
    format!("model: {model}{whose}")
}

fn roled(role: &Role, setup: &Setup<'_>) -> Station {
    let profile = role.profile;
    let yields: Vec<&str> = yields_of(profile.name).iter().map(|each| each.name()).collect();
    let mut detail = vec![
        profile.summary.to_owned(),
        format!("runs when {}", profile.when),
        model_line(role, setup.drive),
        format!("a job yields: {}", yields.join(", ")),
    ];
    detail.extend(profile.endings.iter().map(|ending| format!("ends: {ending}")));
    if role.edited {
        detail.push("this project edited the role's file".to_owned());
    }
    Station {
        kind: Part::Role,
        id: format!("{ROLE_ID}{}", profile.name),
        label: profile.name.to_owned(),
        detail,
        limits: vec![minutes_of(role)],
    }
}

fn actions(roles: &[Role]) -> Vec<&str> {
    let mut found: Vec<&str> = Vec::new();
    for action in roles.iter().flat_map(|role| role.actions.iter()) {
        if !found.contains(&action.as_str()) {
            found.push(action);
        }
    }
    found
}

fn nodes(setup: &Setup<'_>, verbs: &[&str]) -> Vec<Station> {
    let mut nodes: Vec<Station> = STATES.iter().map(|place| placed(Part::State, place, setup)).collect();
    nodes.extend(RESTS.iter().map(|place| placed(Part::Rest, place, setup)));
    nodes.extend(setup.roles.iter().map(|role| roled(role, setup)));
    nodes.extend(verbs.iter().map(|verb| Station {
        kind: Part::Action,
        id: format!("{ACTION_ID}{verb}"),
        label: (*verb).to_owned(),
        detail: vec![format!("hypha {verb}")],
        limits: Vec::new(),
    }));
    nodes.extend(EFFECTS.iter().map(|place| placed(Part::Effect, place, setup)));
    nodes
}

fn edges(setup: &Setup<'_>) -> Vec<Edge> {
    let tables = [SCHEDULER, LADDER, CALLS, WRITES, FEEDS];
    let mut edges: Vec<Edge> = tables
        .iter()
        .flat_map(|table| table.iter())
        .map(|link| linked(link, setup))
        .collect();
    for role in setup.roles {
        edges.extend(role.actions.iter().map(|action| Edge {
            from: format!("{ROLE_ID}{}", role.profile.name),
            to: format!("{ACTION_ID}{action}"),
            label: "may call".to_owned(),
            order: 0,
            limits: Vec::new(),
        }));
    }
    edges
}

#[must_use]
pub fn flow(setup: &Setup<'_>) -> Flow {
    Flow {
        nodes: nodes(setup, &actions(setup.roles)),
        edges: edges(setup),
    }
}
