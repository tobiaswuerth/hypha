use hypha_domain::answers::Failure;
use hypha_domain::kinds::Kind;
use hypha_domain::obstacles::{obstructed, served, wholes};
use hypha_domain::relations::{Item, Relation};
use hypha_domain::values::{Node, Operation};
use hypha_store::Ledger;

use crate::Call;
use crate::graph::create;
use crate::links::connect;
use crate::places::{above, chain};

pub fn obstruct(ledger: &mut Ledger<'_>, call: &Call, task: &Node, draft: &Node) -> Result<String, Failure> {
    served(task, &chain(ledger, task.clone())?)?;
    let goal = create(ledger, call, draft, Operation::Add, 0)?;
    let mut items = vec![
        Item::new(Relation::Blocks, &task.id),
        Item::new(Relation::DerivedFrom, &task.id),
    ];
    let mut aims = above(ledger, &task.id, |whole| whole.kind != Kind::Goal)?;
    aims.retain(|whole| whole.kind == Kind::Goal);
    items.extend(wholes(task, &aims).iter().map(|id| Item::new(Relation::PartOf, id)));
    for item in &items {
        connect(ledger, call, &goal, item)?;
    }
    Ok(obstructed(&task.id, &goal))
}
