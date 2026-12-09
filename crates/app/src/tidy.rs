use hypha_domain::answers::Failure;
use hypha_domain::kinds::Kind;
use hypha_domain::limits::SUMMARY_AFTER;
use hypha_domain::policy::Policy;
use hypha_domain::profiles::TIDY;
use hypha_domain::relations::Relation;
use hypha_domain::tidy::{Mess, changed, crowded, mess, messy};
use hypha_domain::values::{Change, Node, Operation};
use std::collections::BTreeMap;

use hypha_store::{Filter, Ledger};

use crate::Call;
use crate::overview::project;
use crate::ready::{NO_NODE, live};

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Counted {
    at: Option<i64>,
    items: usize,
    lag: usize,
}

const LINKED: [Relation; 3] = [Relation::PartOf, Relation::Supports, Relation::Opposes];

fn due(ledger: &Ledger<'_>) -> Result<bool, Failure> {
    Ok(changed(&ledger.jobs_of(NO_NODE)?, ledger.newest()?))
}

fn scanned(ledger: &Ledger<'_>, policy: &Policy) -> Result<Mess, Failure> {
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
    Ok(Mess {
        project: project(ledger, policy)?,
        ..mess(&nodes, &links, &similar, &causes, SUMMARY_AFTER.value)
    })
}

pub fn items(ledger: &Ledger<'_>, counted: &mut Counted, policy: &Policy) -> Result<(usize, usize, bool), Failure> {
    if !due(ledger)? {
        return Ok((0, 0, false));
    }
    let overview = project(ledger, policy)?.is_some();
    let seq = ledger.newest()?;
    if counted.at == Some(seq) {
        return Ok((counted.items, counted.lag, overview));
    }
    let found = scanned(ledger, policy)?;
    *counted = Counted {
        at: Some(seq),
        items: found.items(),
        lag: found.lag(),
    };
    Ok((counted.items, counted.lag, overview))
}

pub fn running(ledger: &Ledger<'_>, now: i64) -> Result<bool, Failure> {
    for name in live(ledger, now)? {
        if ledger.live_job(&name)?.is_some_and(|job| job.profile == TIDY.name) {
            return Ok(true);
        }
    }
    Ok(false)
}

pub fn wanted(ledger: &Ledger<'_>, call: &Call, policy: &Policy) -> Result<Option<Mess>, Failure> {
    if running(ledger, call.now)? || !due(ledger)? {
        return Ok(None);
    }
    Ok(Some(scanned(ledger, policy)?).filter(|found| messy(found.items(), policy.tidy_at)))
}

pub fn crowded_wanted(ledger: &Ledger<'_>, call: &Call, policy: &Policy) -> Result<Option<Mess>, Failure> {
    if running(ledger, call.now)? || !due(ledger)? {
        return Ok(None);
    }
    Ok(Some(scanned(ledger, policy)?)
        .filter(|found| found.project.is_some() || crowded(found.items(), found.lag(), policy)))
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
