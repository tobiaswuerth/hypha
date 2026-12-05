use hypha_domain::answers::Failure;
use hypha_domain::proofs::PROVER;
use hypha_domain::summaries::{lagging, summarised, summarising};
use hypha_domain::values::Operation;
use hypha_store::{Filter, find, read, write};

use crate::graph::create;
use crate::{Arguments, Call, Setting};

pub fn tended(setting: &Setting, now: i64, entropy: u64, after: usize) -> Result<Vec<String>, Failure> {
    let site = find(&setting.directory)?;
    if read(&site, |ledger| Ok(lagging(&ledger.nodes(&Filter::default())?, after)))?.is_empty() {
        return Ok(Vec::new());
    }
    let hypha = Setting {
        agent: Some(PROVER.to_owned()),
        ..setting.clone()
    };
    let call = Call::new(hypha, now, entropy, Arguments::default());
    write(&site, |ledger| {
        let mut said = Vec::new();
        for (ordinal, area) in lagging(&ledger.nodes(&Filter::default())?, after).iter().enumerate() {
            let task = create(ledger, &call, &summarising(area), Operation::Add, ordinal)?;
            said.push(summarised(&task.id, area));
        }
        Ok(said)
    })
}
