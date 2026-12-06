use std::collections::BTreeSet;

use crate::fields::within;
use crate::kinds::Kind;
use crate::statuses::Status;
use crate::values::Node;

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
pub fn lagging(nodes: &[Node], after: usize) -> Vec<String> {
    areas(nodes)
        .into_iter()
        .filter(|area| overdue(nodes, area, after).is_some())
        .map(str::to_owned)
        .collect()
}

#[must_use]
pub fn overdue<'a>(nodes: &'a [Node], area: &str, after: usize) -> Option<(Option<&'a Node>, usize)> {
    let (summary, newer) = lag(nodes, area);
    (newer >= after).then_some((summary, newer))
}
