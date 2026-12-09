use hypha_domain::answers::Failure;
use hypha_domain::places::anchored;
use hypha_domain::relations::Relation;
use hypha_domain::values::Node;
use hypha_store::Ledger;

use crate::graph::{inward, outward};

pub fn above(ledger: &Ledger<'_>, id: &str, onward: impl Fn(&Node) -> bool) -> Result<Vec<Node>, Failure> {
    let mut seen = vec![id.to_owned()];
    let mut wholes = outward(ledger, id, Relation::PartOf)?;
    let mut found = Vec::new();
    while let Some(whole) = wholes.pop() {
        if seen.contains(&whole.id) {
            continue;
        }
        seen.push(whole.id.clone());
        if onward(&whole) {
            wholes.extend(outward(ledger, &whole.id, Relation::PartOf)?);
        }
        found.push(whole);
    }
    Ok(found)
}

pub fn below(ledger: &Ledger<'_>, id: &str) -> Result<Vec<Node>, Failure> {
    let mut seen = vec![id.to_owned()];
    let mut parts = inward(ledger, id, Relation::PartOf)?;
    let mut found = Vec::new();
    while let Some(part) = parts.pop() {
        if seen.contains(&part.id) {
            continue;
        }
        seen.push(part.id.clone());
        parts.extend(inward(ledger, &part.id, Relation::PartOf)?);
        found.push(part);
    }
    Ok(found)
}

pub fn anchors(ledger: &Ledger<'_>, nodes: &[Node]) -> Result<Vec<bool>, Failure> {
    let mut held = Vec::new();
    for node in nodes {
        held.push(anchored(&above(ledger, &node.id, |_| true)?));
    }
    Ok(held)
}

pub fn chain(ledger: &Ledger<'_>, node: Node) -> Result<Vec<Node>, Failure> {
    let mut chain = above(ledger, &node.id, |_| true)?;
    chain.push(node);
    Ok(chain)
}
