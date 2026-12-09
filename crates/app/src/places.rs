use hypha_domain::answers::Failure;
use hypha_domain::relations::Relation;
use hypha_domain::values::Node;
use hypha_store::Ledger;

use crate::graph::outward;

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

pub fn chain(ledger: &Ledger<'_>, node: Node) -> Result<Vec<Node>, Failure> {
    let mut chain = above(ledger, &node.id, |_| true)?;
    chain.push(node);
    Ok(chain)
}
