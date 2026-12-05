use std::collections::{BTreeMap, BTreeSet, VecDeque};

use crate::answers::{Code, Failure};
use crate::kinds::Kind;
use crate::relations::Relation;
use crate::values::{Lease, Link, Node};

pub const STEPS_AT_EACH_END: usize = 3;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Deadlock {
    pub members: Vec<String>,
    pub unlink: Link,
}

impl Deadlock {
    #[must_use]
    pub fn command(&self) -> String {
        unlinking(&self.unlink)
    }
}

#[must_use]
pub fn unlinking(link: &Link) -> String {
    format!(
        "hypha update {} --unlink {}:{}",
        link.source, link.relation, link.target
    )
}

fn waits<'a>(nodes: &[Node], links: &'a [Link]) -> Vec<&'a Link> {
    let kinds: BTreeMap<&str, Kind> = nodes.iter().map(|node| (node.id.as_str(), node.kind)).collect();
    links.iter().filter(|link| waiting(&kinds, link)).collect()
}

fn waiting(kinds: &BTreeMap<&str, Kind>, link: &Link) -> bool {
    let (Some(&holder), Some(&waiter)) = (kinds.get(link.source.as_str()), kinds.get(link.target.as_str())) else {
        return false;
    };
    match link.relation {
        Relation::Blocks => waiter == Kind::Task,
        Relation::PartOf => holder == Kind::Task && matches!(waiter, Kind::Task | Kind::Goal),
        _ => false,
    }
}

fn newer(link: &Link) -> (i64, &str, &str) {
    (link.seq, link.source.as_str(), link.target.as_str())
}

fn route<'a>(waits: &[&'a Link], from: &str, to: &str) -> Option<Vec<&'a Link>> {
    let mut onward: BTreeMap<&str, Vec<&'a Link>> = BTreeMap::new();
    for &link in waits {
        onward.entry(link.source.as_str()).or_default().push(link);
    }
    let mut came: BTreeMap<&str, &'a Link> = BTreeMap::new();
    let mut seen = BTreeSet::from([from]);
    let mut queue = VecDeque::from([from]);
    while let Some(node) = queue.pop_front() {
        for &link in onward.get(node).into_iter().flatten() {
            if seen.insert(link.target.as_str()) {
                came.insert(link.target.as_str(), link);
                queue.push_back(link.target.as_str());
            }
        }
    }
    if !seen.contains(to) {
        return None;
    }
    let mut path = Vec::new();
    let mut at = to;
    while let Some(&link) = came.get(at) {
        path.push(link);
        at = link.source.as_str();
    }
    path.reverse();
    Some(path)
}

pub fn closing(nodes: &[Node], links: &[Link], new: &Link, kept: i64) -> Result<(), Failure> {
    if waits(nodes, std::slice::from_ref(new)).is_empty() {
        return Ok(());
    }
    let Some(path) = route(&waits(nodes, links), &new.target, &new.source) else {
        return Ok(());
    };
    let steps: Vec<String> = path
        .iter()
        .map(|link| format!("{} {} {}", link.source, link.relation, link.target))
        .collect();
    let newest = path
        .iter()
        .copied()
        .filter(|link| link.seq <= kept)
        .max_by_key(|link| newer(link));
    let fix = newest.map_or_else(
        || "leave out one of the links this call adds".to_owned(),
        |link| {
            format!(
                "unlink one of these first, the newest with {}, or leave the new link out",
                unlinking(link)
            )
        },
    );
    let message = format!(
        "{} {} {} would close a cycle of waiting, since {}: a task waits for what blocks it and a whole for its \
         parts, so {fix}",
        new.source,
        new.relation,
        new.target,
        told(&steps)
    );
    Err(Failure::new(Code::Refused, message))
}

fn told(steps: &[String]) -> String {
    let hidden = steps.len().saturating_sub(STEPS_AT_EACH_END.saturating_mul(2));
    if hidden == 0 {
        return steps.join(", ");
    }
    let head = steps.iter().take(STEPS_AT_EACH_END).cloned();
    let tail = steps
        .iter()
        .skip(steps.len().saturating_sub(STEPS_AT_EACH_END))
        .cloned();
    let shown: Vec<String> = head.chain([format!("{hidden} more")]).chain(tail).collect();
    shown.join(", ")
}

#[must_use]
pub fn deadlocks(nodes: &[Node], links: &[Link]) -> Vec<Deadlock> {
    let live: BTreeSet<&str> = nodes
        .iter()
        .filter(|node| !node.status.settled())
        .map(|node| node.id.as_str())
        .collect();
    let mut left: Vec<&Link> = waits(nodes, links)
        .into_iter()
        .filter(|link| live.contains(link.source.as_str()) && live.contains(link.target.as_str()))
        .collect();
    loop {
        let heads: BTreeSet<&str> = left.iter().map(|link| link.source.as_str()).collect();
        let tails: BTreeSet<&str> = left.iter().map(|link| link.target.as_str()).collect();
        let before = left.len();
        left.retain(|link| tails.contains(link.source.as_str()) && heads.contains(link.target.as_str()));
        if left.len() == before {
            break;
        }
    }
    let mut counted: BTreeSet<&str> = BTreeSet::new();
    let mut found = Vec::new();
    for link in &left {
        let start = link.source.as_str();
        if counted.contains(start) {
            continue;
        }
        let forward = reach(&left, start, true);
        let members: BTreeSet<&str> = reach(&left, start, false).intersection(&forward).copied().collect();
        counted.extend(&members);
        let inside = left
            .iter()
            .copied()
            .filter(|each| members.contains(each.source.as_str()) && members.contains(each.target.as_str()));
        if let Some(unlink) = inside.max_by_key(|each| newer(each)) {
            found.push(Deadlock {
                members: members.into_iter().map(str::to_owned).collect(),
                unlink: unlink.clone(),
            });
        }
    }
    found.sort_by(|one, other| one.members.cmp(&other.members));
    found
}

fn reach<'a>(links: &[&'a Link], start: &'a str, forward: bool) -> BTreeSet<&'a str> {
    let mut reached = BTreeSet::from([start]);
    let mut queue = VecDeque::from([start]);
    while let Some(node) = queue.pop_front() {
        for link in links {
            let (from, to) = if forward {
                (link.source.as_str(), link.target.as_str())
            } else {
                (link.target.as_str(), link.source.as_str())
            };
            if from == node && reached.insert(to) {
                queue.push_back(to);
            }
        }
    }
    reached
}

#[must_use]
pub fn unseen(deadlocks: &[Deadlock], round: i64) -> bool {
    deadlocks.iter().any(|deadlock| deadlock.unlink.seq > round)
}

#[must_use]
pub fn left_in_place(deadlock: &Deadlock, round: Option<&Lease>, now: i64) -> bool {
    round.is_some_and(|held| held.until <= now && deadlock.unlink.seq <= held.seq)
}
