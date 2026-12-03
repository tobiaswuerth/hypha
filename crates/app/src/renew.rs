use hypha_domain::answers::Failure;
use hypha_domain::planning::{PLAN, abandoned};
use hypha_store::{Ledger, find, read, write};

use crate::Setting;

pub fn renew(setting: &Setting, actor: &str, session: u64, now: i64) -> Result<usize, Failure> {
    let site = find(&setting.directory)?;
    let until = now.saturating_add(setting.lease);
    write(&site, |ledger| ledger.renew(actor, session, until))
}

pub fn depart(setting: &Setting, actor: &str, session: u64, now: i64) -> Result<bool, Failure> {
    let site = find(&setting.directory)?;
    write(&site, |ledger| {
        let departed = ledger.depart(actor, session)?;
        if departed {
            hand_back(ledger, actor, now)?;
        }
        Ok(departed)
    })
}

pub fn integrity(setting: &Setting) -> Result<Vec<String>, Failure> {
    let site = find(&setting.directory)?;
    read(&site, |ledger| ledger.integrity())
}

pub fn hand_back(ledger: &mut Ledger<'_>, actor: &str, now: i64) -> Result<(), Failure> {
    let Some(round) = ledger
        .lease(PLAN)?
        .filter(|held| held.owner == actor && held.until > now)
    else {
        return Ok(());
    };
    if abandoned(&round, &ledger.changes(round.seq)?) {
        ledger.drop_lease(PLAN, actor)?;
    } else {
        ledger.release_lease(PLAN, actor, now)?;
    }
    Ok(())
}
