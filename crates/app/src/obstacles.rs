use hypha_domain::answers::Failure;
use hypha_domain::kinds::Kind;
use hypha_domain::obstacles::obstructed;
use hypha_domain::relations::{Item, Relation};
use hypha_domain::values::{Node, Operation};
use hypha_store::Ledger;

use crate::Call;
use crate::graph::{create, outward};
use crate::links::connect;

pub fn obstruct(ledger: &mut Ledger<'_>, call: &Call, task: &Node, draft: &Node) -> Result<String, Failure> {
    let goal = create(ledger, call, draft, Operation::Add, 0)?;
    let mut items = vec![
        Item::new(Relation::Blocks, &task.id),
        Item::new(Relation::DerivedFrom, &task.id),
    ];
    items.extend(
        aims(ledger, &task.id)?
            .iter()
            .map(|aim| Item::new(Relation::PartOf, &aim.id)),
    );
    for item in &items {
        connect(ledger, call, &goal, item)?;
    }
    Ok(obstructed(&task.id, &goal))
}

fn aims(ledger: &Ledger<'_>, task: &str) -> Result<Vec<Node>, Failure> {
    let mut seen = vec![task.to_owned()];
    let mut wholes = outward(ledger, task, Relation::PartOf)?;
    let mut aims = Vec::new();
    while let Some(whole) = wholes.pop() {
        if seen.contains(&whole.id) {
            continue;
        }
        seen.push(whole.id.clone());
        if whole.kind == Kind::Goal {
            aims.push(whole);
        } else {
            wholes.extend(outward(ledger, &whole.id, Relation::PartOf)?);
        }
    }
    Ok(aims)
}
