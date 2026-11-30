use std::path::PathBuf;

use hypha_domain::answers::{Briefing, Failure};
use hypha_domain::health::{Observation, concerns, dotted};
use hypha_store::{Site, create, find, sqlite};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Setting {
    pub directory: PathBuf,
    pub agent: Option<String>,
    pub synced: Vec<String>,
}

#[derive(Debug, Clone, Copy)]
pub struct Verb {
    pub name: &'static str,
    pub summary: &'static str,
    pub agents: bool,
    pub run: fn(&Setting) -> Result<Briefing, Failure>,
}

pub const INIT: Verb = Verb {
    name: "init",
    summary: "Create the project's store in the current folder",
    agents: false,
    run: init,
};
pub const ORIENT: Verb = Verb {
    name: "orient",
    summary: "Where am I, and does anything need my attention?",
    agents: true,
    run: orient,
};
pub const VERBS: [Verb; 2] = [INIT, ORIENT];

pub fn init(setting: &Setting) -> Result<Briefing, Failure> {
    create(&setting.directory).map(|site| brief(setting, &site))
}

pub fn orient(setting: &Setting) -> Result<Briefing, Failure> {
    find(&setting.directory).map(|site| brief(setting, &site))
}

fn brief(setting: &Setting, site: &Site) -> Briefing {
    let store = site.store.display().to_string();
    let observation = Observation {
        sqlite: sqlite(),
        journal: site.journal.clone(),
        store: store.clone(),
        synced: setting.synced.clone(),
    };
    Briefing {
        project: site.project.display().to_string(),
        agent: setting.agent.clone(),
        sqlite: dotted(observation.sqlite),
        concerns: concerns(&observation),
        store,
    }
}
