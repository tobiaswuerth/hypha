mod arrangements;
mod checks;
mod defaults;
mod flowing;
mod given;
mod graph;
mod holds;
mod jobs;
mod links;
mod lost;
mod obstacles;
mod overview;
mod perform;
mod places;
mod plan;
mod playbooks;
mod processes;
mod proofs;
mod ready;
mod records;
mod registry;
mod renew;
mod review;
mod roles;
mod runs;
mod schedule;
mod states;
mod survey;
mod table;
mod tail;
mod templates;
mod texts;
mod tidy;
pub mod verbs;
mod view;
mod waits;
mod work;

use std::path::PathBuf;

use hypha_domain::health::Observation;
use hypha_domain::leases::lease_until;
use hypha_store::{Site, sqlite};

pub use arrangements::{Arranged, arrange, arrange_default, arranged, unarrange};
pub use defaults::{adopt, scheduler};
pub use flowing::{Flowing, MOST_HISTORY, flowing};
pub use given::{Arguments, Given};
pub use hypha_domain::answers::Failure;
pub use hypha_domain::drive::Drive;
pub use hypha_domain::leases::run_end;
pub use hypha_domain::policy::Policy;
pub use hypha_domain::profiles::Role;
pub use hypha_domain::proofs::Halt;
pub use hypha_domain::templates::Template;
pub use hypha_domain::values::HUMAN;
pub use hypha_store::{Trace, Traced, delist, enlist, known};
pub use jobs::{Order, work};
pub use lost::{reclaim, reclaimed};
pub use perform::{admitted, outside, perform};
pub use processes::{CENSUS_SECONDS, Census, Spawned, descendants, processes};
pub use proofs::{Check, Checked};
pub use registry::enlist_here;
pub use renew::{depart, integrity, renew};
pub use roles::{Edit, ignored, keep, reset, roles};
pub use runs::{BEAT_MILLISECONDS, Process, attach, beat, begin, finish};
pub use schedule::{Rounds, Starter, cycle, round, tick};
pub use table::{Context, Form, Opening, Parameter, Salvage, Tail, Verb};
pub use templates::{Offered, offered};
pub use texts::{BRIEFED, INSTRUCTIONS, SETUP};
pub use tidy::Counted;
pub use verbs::add::ADD;
pub use verbs::checkpoint::CHECKPOINT;
pub use verbs::conclude::CONCLUDE;
pub use verbs::drive::DRIVE;
pub use verbs::find::FIND;
pub use verbs::hint::HINT;
pub use verbs::init::INIT;
pub use verbs::next::NEXT;
pub use verbs::orient::ORIENT;
pub use verbs::playbook::PLAYBOOK;
pub use verbs::policy::POLICY;
pub use verbs::review::REVIEW;
pub use verbs::show::SHOW;
pub use verbs::status::STATUS;
pub use verbs::stop::STOP;
pub use verbs::update::UPDATE;
pub use view::{MOST_CHANGES, MOST_JOBS, Running, Snapshot, detail, snapshot, trace};

pub const MCP: &str = "mcp";
pub const SERVE: &str = "serve";
pub const WORK: &str = "work";
pub const CLI_LEASE_SECONDS: i64 = 3_600;
pub const MCP_LEASE_SECONDS: i64 = 900;
pub const VERBS: [Verb; 16] = [
    INIT, ORIENT, NEXT, SHOW, FIND, ADD, UPDATE, CHECKPOINT, CONCLUDE, REVIEW, STATUS, HINT, DRIVE, POLICY, PLAYBOOK,
    STOP,
];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Setting {
    pub directory: PathBuf,
    pub agent: Option<String>,
    pub role: Option<String>,
    pub lease: i64,
    pub run_end: Option<i64>,
    pub home: PathBuf,
}

impl Setting {
    #[must_use]
    pub const fn lease_until(&self, now: i64) -> i64 {
        lease_until(now, self.lease, self.run_end)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Call {
    pub setting: Setting,
    pub actor: String,
    pub named: bool,
    pub session: u64,
    pub now: i64,
    pub entropy: u64,
    pub arguments: Arguments,
}

impl Call {
    #[must_use]
    pub fn new(setting: Setting, now: i64, entropy: u64, arguments: Arguments) -> Self {
        let named = setting.agent.is_some();
        let actor = setting.agent.clone().unwrap_or_else(|| HUMAN.to_owned());
        Self {
            setting,
            actor,
            named,
            session: 0,
            now,
            entropy,
            arguments,
        }
    }

    #[must_use]
    pub fn in_session(self, session: u64, nickname: &str) -> Self {
        let actor = if self.named { self.actor } else { nickname.to_owned() };
        Self { actor, session, ..self }
    }
}

fn observation(site: &Site) -> Observation {
    Observation {
        sqlite: sqlite(),
        journal: site.journal.clone(),
        store: site.store.display().to_string(),
    }
}

#[must_use]
pub fn verb(name: &str) -> Option<&'static Verb> {
    VERBS.iter().find(|verb| verb.name == name)
}
