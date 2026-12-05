use hypha_domain::answers::Failure;
use hypha_domain::kinds::Kind;
use hypha_domain::relations::Relation;
use hypha_domain::values::{Link, Node};
use hypha_domain::waiting::{Deadlock, deadlocks};
use hypha_store::Ledger;

use crate::graph::of_kind;

pub struct Waits {
    pub nodes: Vec<Node>,
    pub links: Vec<Link>,
}

pub fn waits(ledger: &Ledger<'_>) -> Result<Waits, Failure> {
    let mut nodes = ledger.nodes(&of_kind(Kind::Task, None))?;
    nodes.extend(ledger.nodes(&of_kind(Kind::Goal, None))?);
    let mut links = ledger.links_by(Relation::Blocks)?;
    links.extend(ledger.links_by(Relation::PartOf)?);
    Ok(Waits { nodes, links })
}

pub fn cycles(ledger: &Ledger<'_>) -> Result<Vec<Deadlock>, Failure> {
    let Waits { nodes, links } = waits(ledger)?;
    Ok(deadlocks(&nodes, &links))
}
