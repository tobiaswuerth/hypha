use std::collections::BTreeMap;

use hypha_domain::answers::Failure;
use hypha_domain::jobs::unfinished;
use hypha_domain::kinds::Kind;
use hypha_domain::relations::Relation;
use hypha_domain::statuses::Status;
use hypha_domain::stuck::{Record, Stall, stalled};
use hypha_domain::values::{Change, Job, Link, Node};
use hypha_store::{Filter, Ledger};

use crate::graph::of_kind;
use crate::ready::NO_NODE;

const ACTIVE: [Status; 2] = [Status::Open, Status::Claimed];
const SHAPING: [Relation; 2] = [Relation::PartOf, Relation::Blocks];

pub struct Records {
    jobs: BTreeMap<String, Vec<Job>>,
    history: BTreeMap<String, Vec<Change>>,
    links: BTreeMap<String, Vec<Link>>,
    parts: BTreeMap<String, Vec<Node>>,
    rounds: Vec<Job>,
}

impl Records {
    pub fn read(ledger: &Ledger<'_>) -> Result<Self, Failure> {
        let mut jobs = Vec::new();
        let mut history = Vec::new();
        for status in ACTIVE {
            let active = of_kind(Kind::Task, Some(status));
            jobs.extend(ledger.jobs_on(&active)?);
            history.extend(ledger.histories(&active)?);
        }
        let mut links = Vec::new();
        for relation in SHAPING {
            links.extend(ledger.links_by(relation)?);
        }
        let parted = Filter {
            relation: Some(Relation::PartOf),
            ..Filter::default()
        };
        let nodes: BTreeMap<String, Node> = ledger
            .nodes(&parted)?
            .into_iter()
            .map(|node| (node.id.clone(), node))
            .collect();
        Ok(Self {
            parts: parts(&links, &nodes),
            jobs: grouped(jobs, |job| job.node.clone()),
            history: grouped(history, |change| change.entity.clone()),
            links: grouped(links, |link| link.target.clone()),
            rounds: ledger.jobs_of(NO_NODE)?,
        })
    }

    pub fn jobs(&self, task: &str) -> &[Job] {
        self.jobs.get(task).map_or_default(Vec::as_slice)
    }

    pub fn stalled(&self, task: &str, attempts: usize) -> Option<Stall> {
        let record = Record {
            task,
            jobs: self.jobs(task),
            history: self.history.get(task).map_or_default(Vec::as_slice),
            links: self.links.get(task).map_or_default(Vec::as_slice),
            rounds: &self.rounds,
        };
        stalled(&record, attempts)
    }

    pub fn unfinished(&self, task: &str) -> bool {
        let parts = self.parts.get(task).map_or_default(Vec::as_slice);
        unfinished(task, self.jobs(task), parts, &self.rounds)
    }
}

fn grouped<T>(items: Vec<T>, key: impl Fn(&T) -> String) -> BTreeMap<String, Vec<T>> {
    let mut groups: BTreeMap<String, Vec<T>> = BTreeMap::new();
    for item in items {
        groups.entry(key(&item)).or_default().push(item);
    }
    groups
}

fn parts(links: &[Link], nodes: &BTreeMap<String, Node>) -> BTreeMap<String, Vec<Node>> {
    let mut parts: BTreeMap<String, Vec<Node>> = BTreeMap::new();
    let sourced = links
        .iter()
        .filter(|link| link.relation == Relation::PartOf)
        .filter_map(|link| nodes.get(&link.source).map(|source| (&link.target, source)));
    for (target, source) in sourced {
        parts.entry(target.clone()).or_default().push(source.clone());
    }
    parts
}
