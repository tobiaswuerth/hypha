use std::collections::BTreeMap;

use crate::ago::span;
use crate::kinds::Kind;
use crate::limits::{IDLE_SECONDS, LONG_SECONDS, SUMMARY_AFTER};
use crate::ranking::{live, stale};
use crate::relations::Relation;
use crate::render::line::line;
use crate::render::lists::DOT;
use crate::render::orient::Progress;
use crate::statuses::Status;
use crate::summaries::{areas, overdue};
use crate::values::{Lease, Link, Node};
use crate::waiting::{Deadlock, deadlocks, left_in_place};
use crate::work::complete;

pub use crate::troubles::{TROUBLES, Trouble};

pub const OWN_TEST: &str = "own test";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Concern {
    pub trouble: Trouble,
    pub subject: String,
    pub command: String,
    pub asking: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Survey {
    pub nodes: Vec<Node>,
    pub links: Vec<Link>,
    pub causes: BTreeMap<String, String>,
    pub verified: BTreeMap<String, String>,
    pub checkpoints: BTreeMap<String, i64>,
    pub stuck: BTreeMap<String, usize>,
    pub unmet: BTreeMap<String, usize>,
    pub actor: String,
    pub human: bool,
    pub driven: bool,
    pub round: Option<Lease>,
    pub now: i64,
}

type Ends<'a> = BTreeMap<(Relation, &'a str), Vec<&'a str>>;

struct Atlas<'a> {
    nodes: BTreeMap<&'a str, &'a Node>,
    out: Ends<'a>,
    back: Ends<'a>,
}

impl<'a> Atlas<'a> {
    fn new(nodes: &'a [Node], links: &'a [Link]) -> Self {
        let mut out: Ends<'a> = BTreeMap::new();
        let mut back: Ends<'a> = BTreeMap::new();
        for link in links {
            let (source, target) = (link.source.as_str(), link.target.as_str());
            out.entry((link.relation, source)).or_default().push(target);
            back.entry((link.relation, target)).or_default().push(source);
        }
        let nodes = nodes.iter().map(|node| (node.id.as_str(), node)).collect();
        Self { nodes, out, back }
    }

    fn ends(&self, ends: &Ends<'a>, relation: Relation, id: &'a str) -> Vec<&'a Node> {
        let ids = ends.get(&(relation, id)).map_or(&[][..], Vec::as_slice);
        ids.iter().filter_map(|other| self.nodes.get(other).copied()).collect()
    }

    fn out(&self, relation: Relation, id: &'a str) -> Vec<&'a Node> {
        self.ends(&self.out, relation, id)
    }

    fn back(&self, relation: Relation, id: &'a str) -> Vec<&'a Node> {
        self.ends(&self.back, relation, id)
    }
}

#[must_use]
pub fn audit(survey: &Survey) -> Vec<Concern> {
    let atlas = Atlas::new(&survey.nodes, &survey.links);
    let mut concerns = Vec::new();
    for node in &survey.nodes {
        let checks = [
            marked(survey, node),
            stuck(survey, node),
            unmet(survey, node),
            unproven(&atlas, node),
            unverified(&atlas, survey, node),
            verified(survey, node),
            contradicted(&atlas, node),
            quiet(survey, node),
            long(survey, node),
            settled(&atlas, node).filter(|_| !survey.unmet.contains_key(&node.id)),
            untested(&atlas, node),
            idle(&atlas, survey, node),
        ];
        concerns.extend(checks.into_iter().flatten());
    }
    for deadlock in deadlocks(&survey.nodes, &survey.links) {
        concerns.extend(deadlocked(&atlas, survey, &deadlock));
    }
    concerns.extend(areas(&survey.nodes).into_iter().filter_map(|area| behind(survey, area)));
    if survey.human && survey.driven {
        concerns.retain(|concern| !concern.trouble.handled());
    }
    concerns.sort_by_key(|concern| concern.trouble);
    concerns
}

fn concern(trouble: Trouble, subject: String, command: String) -> Concern {
    Concern {
        trouble,
        subject,
        command,
        asking: true,
    }
}

fn quietly(survey: &Survey, concern: Concern) -> Concern {
    Concern {
        asking: !(survey.human && survey.driven),
        ..concern
    }
}

fn deadlocked(atlas: &Atlas<'_>, survey: &Survey, deadlock: &Deadlock) -> Option<Concern> {
    if survey.human && survey.driven && !left_in_place(deadlock, survey.round.as_ref(), survey.now) {
        return None;
    }
    let titles: Vec<String> = deadlock
        .members
        .iter()
        .filter_map(|id| atlas.nodes.get(id.as_str()))
        .map(|node| format!("{} \"{}\"", node.id, node.title))
        .collect();
    let subject = format!("{} wait on each other", titles.join(", "));
    Some(concern(Trouble::Deadlock, subject, deadlock.command()))
}

fn marked(survey: &Survey, node: &Node) -> Option<Concern> {
    if !node.review {
        return None;
    }
    let cause = survey
        .causes
        .get(&node.id)
        .map_or_else(String::new, |cause| format!("{DOT}{cause}"));
    let command = format!("hypha update {} --reviewed", node.id);
    let marked = concern(Trouble::Marked, format!("{}{cause}", line(node, &[])), command);
    Some(quietly(survey, marked))
}

fn stuck(survey: &Survey, node: &Node) -> Option<Concern> {
    let runs = survey.stuck.get(&node.id)?;
    let subject = format!(
        "{}{DOT}{runs} runs without a result, and a planning round left it as it was",
        line(node, &[])
    );
    let command = format!(
        "hypha add task \"<part>\" --parent {} --criterion \"<how to tell>\", or hypha update {} --status dropped",
        node.id, node.id
    );
    Some(concern(Trouble::Stuck, subject, command))
}

fn unmet(survey: &Survey, node: &Node) -> Option<Concern> {
    let rounds = survey.unmet.get(&node.id)?;
    let subject = format!(
        "{}{DOT}its tasks are all settled, and {rounds} planning rounds left it unmet",
        line(node, &[])
    );
    let command = format!(
        "hypha add task \"<another way>\" --parent {} --criterion \"<how to tell>\", or hypha update {} --status met",
        node.id, node.id
    );
    Some(concern(Trouble::Unmet, subject, command))
}

fn unproven(atlas: &Atlas<'_>, node: &Node) -> Option<Concern> {
    let sources: Vec<Kind> = atlas
        .out(Relation::DerivedFrom, &node.id)
        .iter()
        .map(|source| source.kind)
        .collect();
    if !node.lacks_evidence(&sources) {
        return None;
    }
    let command = format!("hypha update {} --refs <file#L10-20>", node.id);
    Some(concern(Trouble::Unproven, line(node, &[]), command))
}

fn unverified(atlas: &Atlas<'_>, survey: &Survey, node: &Node) -> Option<Concern> {
    if node.kind != Kind::Finding || node.status != Status::Stated || node.no_result() {
        return None;
    }
    let done: Vec<&str> = atlas
        .out(Relation::DerivedFrom, &node.id)
        .into_iter()
        .filter(|source| source.kind == Kind::Task && source.status == Status::Done)
        .map(|source| source.id.as_str())
        .collect();
    if done.is_empty() {
        return None;
    }
    let subject = format!("{}{DOT}from {}", line(node, &[]), done.join(", "));
    let command = if node.author == survey.actor {
        format!(
            "another agent verifies it, or hypha update {} --status verified --test <name>",
            node.id
        )
    } else {
        format!("hypha update {} --status verified", node.id)
    };
    Some(quietly(survey, concern(Trouble::Unverified, subject, command)))
}

fn verified(survey: &Survey, node: &Node) -> Option<Concern> {
    let detail = survey
        .verified
        .get(&node.id)
        .filter(|detail| node.status == Status::Verified && detail.starts_with(OWN_TEST))?;
    let subject = format!("{}{DOT}verified by {detail}", line(node, &[]));
    Some(concern(
        Trouble::SelfVerified,
        subject,
        format!("hypha show {}", node.id),
    ))
}

#[must_use]
pub fn contradictions<'a>(nodes: &'a [Node], links: &'a [Link]) -> Vec<&'a Node> {
    let atlas = Atlas::new(nodes, links);
    nodes.iter().filter(|node| opposed(&atlas, node)).collect()
}

fn opposed(atlas: &Atlas<'_>, node: &Node) -> bool {
    let holds = |relation| {
        atlas
            .back(relation, &node.id)
            .iter()
            .any(|source| source.status.current())
    };
    holds(Relation::Supports) && holds(Relation::Opposes)
}

fn contradicted(atlas: &Atlas<'_>, node: &Node) -> Option<Concern> {
    if !opposed(atlas, node) {
        return None;
    }
    let command = format!("hypha find --linked {} --relation opposes", node.id);
    Some(concern(Trouble::Contradicted, line(node, &[]), command))
}

fn quiet(survey: &Survey, node: &Node) -> Option<Concern> {
    let claim = node
        .claim
        .as_ref()
        .filter(|claim| claim.owner != survey.actor && live(claim, survey.now))?;
    let checkpoint = survey.checkpoints.get(&node.id).copied();
    if !stale(claim, checkpoint, survey.now) {
        return None;
    }
    let active = checkpoint.unwrap_or_default().max(claim.taken_at);
    let silence = span(survey.now.saturating_sub(active));
    let subject = format!("{} on {}, no checkpoint for {silence}", claim.owner, node.id);
    let command = if survey.human {
        format!("hypha update {} --status open", node.id)
    } else {
        format!("hypha next --task {}", node.id)
    };
    Some(concern(Trouble::Stale, subject, command))
}

fn long(survey: &Survey, node: &Node) -> Option<Concern> {
    let claim = node.claim.as_ref().filter(|claim| live(claim, survey.now))?;
    let held = survey.now.saturating_sub(claim.taken_at);
    if node.status != Status::Claimed || held < LONG_SECONDS.seconds() {
        return None;
    }
    let subject = format!("{} on {}, claimed {} ago", claim.owner, node.id, span(held));
    let command = format!(
        "hypha add task \"<part>\" --parent {} --criterion \"<how to tell>\"",
        node.id
    );
    Some(concern(Trouble::Long, subject, command))
}

fn settled(atlas: &Atlas<'_>, node: &Node) -> Option<Concern> {
    if node.kind != Kind::Goal || node.status != Status::Open {
        return None;
    }
    let tasks = atlas
        .back(Relation::PartOf, &node.id)
        .into_iter()
        .filter(|part| part.kind == Kind::Task)
        .cloned()
        .collect();
    let progress = Progress {
        goal: node.clone(),
        tasks,
    };
    if !complete(&progress) {
        return None;
    }
    let count = progress.tasks.len();
    let subject = format!(
        "{}{DOT}{count} of {count} tasks settled; check its criterion",
        line(node, &[])
    );
    let command = format!("hypha update {} --status met", node.id);
    Some(concern(Trouble::Settled, subject, command))
}

fn untested(atlas: &Atlas<'_>, node: &Node) -> Option<Concern> {
    let open = node.kind == Kind::Hypothesis && node.status == Status::Open;
    if !open || !node.criterion.is_empty() || !atlas.back(Relation::Tests, &node.id).is_empty() {
        return None;
    }
    let command = format!(
        "hypha add task \"<how to test it>\" --criterion \"<what result settles it>\" --link tests:{}",
        node.id
    );
    Some(concern(Trouble::Untested, line(node, &[]), command))
}

fn idle(atlas: &Atlas<'_>, survey: &Survey, node: &Node) -> Option<Concern> {
    if node.kind != Kind::Task || node.status != Status::Open {
        return None;
    }
    let blocked = atlas
        .back(Relation::Blocks, &node.id)
        .iter()
        .any(|blocker| !blocker.status.settled());
    let untouched = survey.now.saturating_sub(node.updated_at);
    if blocked || untouched < IDLE_SECONDS.seconds() {
        return None;
    }
    let subject = format!("{}{DOT}untouched for {}", line(node, &[]), span(untouched));
    let caller = if survey.human { "HYPHA_AGENT=human " } else { "" };
    Some(concern(
        Trouble::Idle,
        subject,
        format!("{caller}hypha next --task {}", node.id),
    ))
}

fn behind(survey: &Survey, area: &str) -> Option<Concern> {
    let (summary, newer) = overdue(&survey.nodes, area, SUMMARY_AFTER.value)?;
    let subject = match summary {
        Some(summary) => format!("{area}: {newer} nodes newer than {}", summary.id),
        None => format!("{area}: {newer} nodes and no summary"),
    };
    let command = format!("hypha add summary \"<what {area} holds>\" --area {area} --body \"<its state>\"");
    Some(concern(Trouble::Behind, subject, command))
}
