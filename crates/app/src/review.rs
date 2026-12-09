use std::collections::BTreeMap;

use hypha_domain::answers::Failure;
use hypha_domain::jobs::{awaits_review, reviews};
use hypha_domain::kinds::Kind;
use hypha_domain::policy::Policy;
use hypha_domain::relations::Relation;
use hypha_domain::render::jobs::under_review;
use hypha_domain::statuses::Status;
use hypha_domain::tidy::outlived;
use hypha_domain::values::{Job, Node};
use hypha_store::{Filter, Ledger};

use crate::graph::{inward, of_kind};
use crate::ready::live;
use crate::verbs::show::displayed;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pending {
    pub task: Node,
    pub findings: Vec<Node>,
}

struct Derived {
    findings: Vec<Node>,
    sources: BTreeMap<String, Vec<Node>>,
    jobs: BTreeMap<String, Vec<Job>>,
}

impl Derived {
    fn read(ledger: &Ledger<'_>) -> Result<Self, Failure> {
        let derived = Filter {
            kind: Some(Kind::Task),
            relation: Some(Relation::DerivedFrom),
            ..Filter::default()
        };
        let aims = aims(ledger)?;
        let tasks: BTreeMap<String, Node> = ledger
            .nodes(&derived)?
            .into_iter()
            .filter(|task| task.status.settled() && !outlived(aims.get(&task.id).map_or_default(Vec::as_slice)))
            .map(|task| (task.id.clone(), task))
            .collect();
        let mut sources: BTreeMap<String, Vec<Node>> = BTreeMap::new();
        for link in ledger.links_by(Relation::DerivedFrom)? {
            if let Some(task) = tasks.get(&link.target) {
                sources.entry(link.source).or_default().push(task.clone());
            }
        }
        let mut jobs: BTreeMap<String, Vec<Job>> = BTreeMap::new();
        for job in ledger.jobs_on(&derived)? {
            jobs.entry(job.node.clone()).or_default().push(job);
        }
        Ok(Self {
            findings: ledger.nodes(&of_kind(Kind::Finding, Some(Status::Stated)))?,
            sources,
            jobs,
        })
    }

    fn settled(&self, finding: &Node) -> &[Node] {
        self.sources.get(&finding.id).map_or_default(Vec::as_slice)
    }

    fn jobs(&self, tasks: &[Node]) -> Vec<Job> {
        tasks
            .iter()
            .filter_map(|task| self.jobs.get(&task.id))
            .flatten()
            .cloned()
            .collect()
    }
}

fn aims(ledger: &Ledger<'_>) -> Result<BTreeMap<String, Vec<Status>>, Failure> {
    let goals: BTreeMap<String, Status> = ledger
        .nodes(&of_kind(Kind::Goal, None))?
        .into_iter()
        .map(|goal| (goal.id, goal.status))
        .collect();
    let mut aims: BTreeMap<String, Vec<Status>> = BTreeMap::new();
    for link in ledger.links_by(Relation::PartOf)? {
        if let Some(status) = goals.get(&link.target) {
            aims.entry(link.source).or_default().push(*status);
        }
    }
    Ok(aims)
}

pub fn awaiting_review(ledger: &Ledger<'_>, now: i64, policy: &Policy) -> Result<Vec<Node>, Failure> {
    let live = live(ledger, now)?;
    let derived = Derived::read(ledger)?;
    let mut waiting: Vec<Node> = Vec::new();
    for finding in &derived.findings {
        let tasks = derived.settled(finding);
        let Some(task) = tasks.first() else {
            continue;
        };
        let known = waiting.iter().any(|each| each.id == task.id);
        if !known && awaits_review(finding, &derived.jobs(tasks), &live, policy.reviews) {
            waiting.push(task.clone());
        }
    }
    Ok(waiting)
}

pub fn pending(ledger: &Ledger<'_>, now: i64, policy: &Policy) -> Result<Option<Pending>, Failure> {
    let Some(task) = awaiting_review(ledger, now, policy)?.into_iter().next() else {
        return Ok(None);
    };
    let mut findings = inward(ledger, &task.id, Relation::DerivedFrom)?;
    findings.retain(|each| each.kind == Kind::Finding && each.status == Status::Stated);
    Ok(Some(Pending { task, findings }))
}

pub fn awaiting(ledger: &Ledger<'_>, policy: &Policy) -> Result<BTreeMap<String, usize>, Failure> {
    let derived = Derived::read(ledger)?;
    let mut counts = BTreeMap::new();
    for finding in &derived.findings {
        let tasks = derived.settled(finding);
        if reviews(finding, &derived.jobs(tasks)) >= policy.reviews {
            continue;
        }
        for task in tasks {
            *counts.entry(task.id.clone()).or_default() += 1;
        }
    }
    Ok(counts)
}

pub fn matter(ledger: &Ledger<'_>, pending: &Pending, now: i64) -> Result<String, Failure> {
    let mut shown = under_review(&pending.task);
    for finding in &pending.findings {
        shown.push('\n');
        shown.push_str(&displayed(ledger, finding.clone(), None, now)?);
    }
    Ok(shown)
}
