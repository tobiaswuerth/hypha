use hypha_domain::answers::Failure;
use hypha_domain::kinds::Kind;
use hypha_domain::policy::Policy;
use hypha_domain::relations::Relation;
use hypha_domain::tidy::{Mess, changed, mess, messy};
use hypha_domain::values::{Change, Node, Operation};
use std::collections::BTreeMap;

use hypha_store::{Filter, Ledger};

use crate::Call;
use crate::ready::{NO_NODE, live};

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Counted {
    at: Option<i64>,
    items: usize,
}

const LINKED: [Relation; 3] = [Relation::PartOf, Relation::Supports, Relation::Opposes];

fn due(ledger: &Ledger<'_>) -> Result<bool, Failure> {
    Ok(changed(&ledger.jobs_of(NO_NODE)?, ledger.newest()?))
}

fn scanned(ledger: &Ledger<'_>) -> Result<Mess, Failure> {
    let mut nodes = ledger.nodes(&Filter::default())?;
    nodes.sort_by_key(|node| node.created_seq);
    let mut links = Vec::new();
    for relation in LINKED {
        links.extend(ledger.links_by(relation)?);
    }
    let similar = similar(ledger, &nodes)?;
    let mut causes = BTreeMap::new();
    for node in nodes.iter().filter(|node| node.review) {
        causes.extend(marking(ledger, &node.id)?.map(|change| (node.id.clone(), change.detail)));
    }
    Ok(mess(&nodes, &links, &similar, &causes))
}

pub fn items(ledger: &Ledger<'_>, counted: &mut Counted) -> Result<usize, Failure> {
    if !due(ledger)? {
        return Ok(0);
    }
    let seq = ledger.newest()?;
    if counted.at == Some(seq) {
        return Ok(counted.items);
    }
    let items = scanned(ledger)?.items();
    *counted = Counted { at: Some(seq), items };
    Ok(items)
}

pub fn wanted(ledger: &Ledger<'_>, call: &Call, policy: &Policy) -> Result<Option<Mess>, Failure> {
    let alone = live(ledger, call.now)?.iter().all(|name| *name == call.actor);
    if !alone {
        return Ok(None);
    }
    if !due(ledger)? {
        return Ok(None);
    }
    Ok(Some(scanned(ledger)?).filter(|found| messy(found.items(), policy.tidy_at)))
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

pub fn marking(ledger: &Ledger<'_>, id: &str) -> Result<Option<Change>, Failure> {
    let history: Vec<Change> = ledger.history(id)?;
    Ok(history
        .into_iter()
        .rev()
        .find(|change| change.operation == Operation::Review))
}
