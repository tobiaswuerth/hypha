use std::collections::BTreeSet;

use crate::fields::within;
use crate::kinds::Kind;
use crate::statuses::Status;
use crate::values::Node;

pub const BEHIND_NODES: usize = 10;
pub const SUMMARISING: &str = "summari";

#[must_use]
pub fn areas(nodes: &[Node]) -> BTreeSet<&str> {
    nodes
        .iter()
        .map(|node| node.area.as_str())
        .filter(|area| !area.is_empty())
        .collect()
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

#[must_use]
pub fn lagging(nodes: &[Node]) -> Vec<String> {
    areas(nodes)
        .into_iter()
        .filter(|area| overdue(nodes, area).is_some())
        .map(str::to_owned)
        .collect()
}

#[must_use]
pub fn summarised(id: &str, area: &str) -> String {
    format!("added {id} \"Summarise {area}\": {area} is behind its summary")
}

#[must_use]
pub fn summarising(area: &str) -> Node {
    Node {
        criterion: format!("a current summary covers {area}"),
        area: area.to_owned(),
        priority: 3,
        ..Node::new("", Kind::Task, &format!("Summarise {area}"))
    }
}

#[must_use]
pub fn overdue<'a>(nodes: &'a [Node], area: &str) -> Option<(Option<&'a Node>, usize)> {
    let (summary, newer) = lag(nodes, area);
    let summarised = nodes.iter().any(|node| {
        let current = matches!(node.status, Status::Open | Status::Claimed);
        node.kind == Kind::Task && current && node.area == area && node.title.to_lowercase().starts_with(SUMMARISING)
    });
    (newer >= BEHIND_NODES && !summarised).then_some((summary, newer))
}
