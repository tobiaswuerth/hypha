use hypha_domain::answers::Failure;
use hypha_domain::kinds::Kind;
use hypha_domain::relations::Relation;
use hypha_domain::tidy::{Mess, changed, mess, messy};
use hypha_domain::values::Node;
use hypha_store::{Filter, Ledger};

use crate::Call;
use crate::ready::{NO_NODE, live};

const LINKED: [Relation; 3] = [Relation::PartOf, Relation::Supports, Relation::Opposes];

pub fn looked(ledger: &Ledger<'_>) -> Result<Option<Mess>, Failure> {
    if !changed(&ledger.jobs_of(NO_NODE)?, ledger.newest()?) {
        return Ok(None);
    }
    let mut nodes = ledger.nodes(&Filter::default())?;
    nodes.sort_by_key(|node| node.created_seq);
    let mut links = Vec::new();
    for relation in LINKED {
        links.extend(ledger.links_by(relation)?);
    }
    let similar = similar(ledger, &nodes)?;
    Ok(Some(mess(&nodes, &links, &similar)))
}

pub fn items(ledger: &Ledger<'_>) -> Result<usize, Failure> {
    Ok(looked(ledger)?.map_or(0, |found| found.items()))
}

pub fn wanted(ledger: &Ledger<'_>, call: &Call) -> Result<Option<Mess>, Failure> {
    let alone = live(ledger, call.now)?.iter().all(|name| *name == call.actor);
    if !alone {
        return Ok(None);
    }
    Ok(looked(ledger)?.filter(|found| messy(found.items())))
}

fn similar(ledger: &Ledger<'_>, nodes: &[Node]) -> Result<Vec<(String, String)>, Failure> {
    let mut pairs = Vec::new();
    for node in nodes
        .iter()
        .filter(|node| node.kind == Kind::Finding && node.status.current())
    {
        for found in ledger.similar(Kind::Finding, &node.title)? {
            if found.strong && found.node.id != node.id {
                pairs.push((node.id.clone(), found.node.id));
            }
        }
    }
    Ok(pairs)
}
