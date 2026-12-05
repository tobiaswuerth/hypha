use std::collections::{BTreeMap, BTreeSet};

use crate::ago::span;
use crate::fields::within;
use crate::jobs::MOST_REVIEWS;
use crate::kinds::Kind;
use crate::ranking::{live, stale};
use crate::relations::Relation;
use crate::render::line::line;
use crate::render::lists::{DOT, number};
use crate::render::orient::Progress;
use crate::statuses::Status;
use crate::values::{Link, Node};
use crate::work::complete;

pub const IDLE_SECONDS: i64 = 86_400;
pub const LONG_SECONDS: i64 = 7_200;
pub const BEHIND_NODES: usize = 10;
pub const OWN_TEST: &str = "own test";
pub const SUMMARISING: &str = "summari";

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Trouble {
    Marked,
    Unproven,
    Unverified,
    SelfVerified,
    Contradicted,
    Stale,
    Long,
    Settled,
    Untested,
    Behind,
    Idle,
}

pub const TROUBLES: [Trouble; 11] = [
    Trouble::Marked,
    Trouble::Unproven,
    Trouble::Unverified,
    Trouble::SelfVerified,
    Trouble::Contradicted,
    Trouble::Stale,
    Trouble::Long,
    Trouble::Settled,
    Trouble::Untested,
    Trouble::Behind,
    Trouble::Idle,
];

impl Trouble {
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Marked => "MARKED",
            Self::Unproven => "EVIDENCE",
            Self::Unverified => "VERIFY",
            Self::SelfVerified => "OWN TEST",
            Self::Contradicted => "CONTRADICT",
            Self::Stale => "STALE",
            Self::Long => "SPLIT",
            Self::Settled => "SETTLED",
            Self::Untested => "UNTESTED",
            Self::Behind => "SUMMARY",
            Self::Idle => "IDLE",
        }
    }

    #[must_use]
    pub fn counted(self, count: usize) -> String {
        let (one, many) = match self {
            Self::Marked => ("node marked for review", "nodes marked for review"),
            Self::Unproven => ("finding without evidence", "findings without evidence"),
            Self::Unverified => (
                "finding of a done task not verified",
                "findings of done tasks not verified",
            ),
            Self::SelfVerified => (
                "finding verified by its author's test",
                "findings verified by their author's test",
            ),
            Self::Contradicted => ("node both supported and opposed", "nodes both supported and opposed"),
            Self::Stale => ("stale claim", "stale claims"),
            Self::Long => ("claim held over 2 h", "claims held over 2 h"),
            Self::Settled => (
                "open goal with all its tasks settled",
                "open goals with all their tasks settled",
            ),
            Self::Untested => ("hypothesis nothing tests", "hypotheses nothing tests"),
            Self::Behind => ("area behind its summary", "areas behind their summary"),
            Self::Idle => ("ready task nobody took for a day", "ready tasks nobody took for a day"),
        };
        number(count, one, many)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Concern {
    pub trouble: Trouble,
    pub subject: String,
    pub command: String,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Survey {
    pub nodes: Vec<Node>,
    pub links: Vec<Link>,
    pub causes: BTreeMap<String, String>,
    pub verified: BTreeMap<String, String>,
    pub checkpoints: BTreeMap<String, i64>,
    pub reviews: BTreeMap<String, usize>,
    pub actor: String,
    pub human: bool,
    pub driven: bool,
    pub now: i64,
}

type Ends<'a> = BTreeMap<(Relation, &'a str), Vec<&'a str>>;

struct Atlas<'a> {
    nodes: BTreeMap<&'a str, &'a Node>,
    out: Ends<'a>,
    back: Ends<'a>,
}

impl<'a> Atlas<'a> {
    fn new(survey: &'a Survey) -> Self {
        let mut out: Ends<'a> = BTreeMap::new();
        let mut back: Ends<'a> = BTreeMap::new();
        for link in &survey.links {
            let (source, target) = (link.source.as_str(), link.target.as_str());
            out.entry((link.relation, source)).or_default().push(target);
            back.entry((link.relation, target)).or_default().push(source);
        }
        let nodes = survey.nodes.iter().map(|node| (node.id.as_str(), node)).collect();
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
    let atlas = Atlas::new(survey);
    let mut concerns = Vec::new();
    for node in &survey.nodes {
        let checks = [
            marked(survey, node),
            unproven(&atlas, node),
            unverified(&atlas, survey, node),
            verified(survey, node),
            contradicted(&atlas, node),
            quiet(survey, node),
            long(survey, node),
            settled(&atlas, node),
            untested(&atlas, node),
            idle(&atlas, survey, node),
        ];
        concerns.extend(checks.into_iter().flatten());
    }
    let areas: BTreeSet<&str> = survey
        .nodes
        .iter()
        .map(|node| node.area.as_str())
        .filter(|area| !area.is_empty())
        .collect();
    concerns.extend(areas.into_iter().filter_map(|area| behind(survey, area)));
    concerns.sort_by_key(|concern| concern.trouble);
    concerns
}

fn concern(trouble: Trouble, subject: String, command: String) -> Concern {
    Concern {
        trouble,
        subject,
        command,
    }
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
    Some(concern(Trouble::Marked, format!("{}{cause}", line(node, &[])), command))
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
    let reviews = survey.reviews.get(&node.id).copied().unwrap_or_default();
    let reviewing = survey.human && survey.driven;
    let queued = reviewing && reviews < MOST_REVIEWS;
    if node.kind != Kind::Finding || node.status != Status::Stated || node.no_result() || queued {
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
    let left = if reviewing {
        format!("{DOT}{reviews} reviews left it open")
    } else {
        String::new()
    };
    let subject = format!("{}{DOT}from {}{left}", line(node, &[]), done.join(", "));
    let command = if node.author == survey.actor {
        format!(
            "another agent verifies it, or hypha update {} --status verified --test <name>",
            node.id
        )
    } else {
        format!("hypha update {} --status verified", node.id)
    };
    Some(concern(Trouble::Unverified, subject, command))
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

fn contradicted(atlas: &Atlas<'_>, node: &Node) -> Option<Concern> {
    let holds = |relation| {
        atlas
            .back(relation, &node.id)
            .iter()
            .any(|source| source.status.current())
    };
    if !holds(Relation::Supports) || !holds(Relation::Opposes) {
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
    if node.status != Status::Claimed || held < LONG_SECONDS {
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
    if blocked || untouched < IDLE_SECONDS {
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

#[must_use]
pub fn lag<'a>(nodes: &'a [Node], area: &str) -> (Option<&'a Node>, usize) {
    let summary = nodes
        .iter()
        .filter(|node| node.kind == Kind::Summary && node.status == Status::Current && node.area == area)
        .max_by_key(|node| node.created_seq);
    let since = summary.map_or(0, |summary| summary.created_seq);
    let newer = nodes
        .iter()
        .filter(|node| within(&node.area, area) && node.created_seq > since)
        .count();
    (summary, newer)
}

fn behind(survey: &Survey, area: &str) -> Option<Concern> {
    let (summary, newer) = lag(&survey.nodes, area);
    let summarising = survey.nodes.iter().any(|node| {
        let current = matches!(node.status, Status::Open | Status::Claimed);
        node.kind == Kind::Task && current && node.area == area && node.title.to_lowercase().starts_with(SUMMARISING)
    });
    if newer < BEHIND_NODES || summarising {
        return None;
    }
    let subject = match summary {
        Some(summary) => format!("{area}: {newer} nodes newer than {}", summary.id),
        None => format!("{area}: {newer} nodes and no summary"),
    };
    let command = format!(
        "hypha add task \"Summarise {area}\" --criterion \"a current summary covers {area}\" --area {area} --priority 3"
    );
    Some(concern(Trouble::Behind, subject, command))
}
