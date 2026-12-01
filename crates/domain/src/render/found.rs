use crate::kinds::Kind;
use crate::render::line::{line, markers};
use crate::render::lists::{more, number};
use crate::values::{Marker, Node};

pub const MOST_FOUND: usize = 20;
pub const MOST_LIMIT: usize = MOST_FOUND * 5;
pub const PARTIAL: &str = "no node has all words; nodes with some:";
pub const NOTHING_FOUND: &str = "no node matches: try other words or fewer filters";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Hit {
    pub node: Node,
    pub checkpoint: Option<i64>,
    pub sources: Vec<Kind>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Matches {
    pub hits: Vec<Hit>,
    pub total: usize,
    pub partial: bool,
    pub now: i64,
}

#[must_use]
pub fn limited(limit: Option<i64>) -> usize {
    limit.map_or(MOST_FOUND, |limit| {
        usize::try_from(limit).unwrap_or_default().clamp(1, MOST_LIMIT)
    })
}

#[must_use]
pub fn found(matches: &Matches) -> String {
    let first = if matches.partial {
        PARTIAL.to_owned()
    } else if matches.total == 0 {
        NOTHING_FOUND.to_owned()
    } else {
        format!("found {}", number(matches.total, "node", "nodes"))
    };
    let mut lines = vec![first];
    lines.extend(matches.hits.iter().map(|hit| line(&hit.node, &marks(hit, matches.now))));
    let hidden = matches.total.saturating_sub(matches.hits.len());
    if hidden > 0 {
        let call = format!("find again with --limit up to {MOST_LIMIT}, or with more filters");
        lines.push(more(hidden, &call));
    }
    lines.join("\n") + "\n"
}

fn marks(hit: &Hit, now: i64) -> Vec<Marker> {
    let mut marks = markers(&hit.node, now);
    if hit.node.lacks_evidence(&hit.sources) {
        marks.push(Marker::NoEvidence);
    }
    if let Some(at) = hit.checkpoint {
        marks.push(Marker::Checkpointed {
            elapsed: now.saturating_sub(at),
        });
    }
    marks
}
