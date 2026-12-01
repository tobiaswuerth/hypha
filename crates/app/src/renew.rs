use hypha_domain::answers::Failure;
use hypha_store::{find, read, write};

use crate::Setting;

pub fn renew(setting: &Setting, actor: &str, session: u64, now: i64) -> Result<usize, Failure> {
    let site = find(&setting.directory)?;
    let until = now.saturating_add(setting.lease);
    write(&site, |ledger| ledger.renew(actor, session, until))
}

pub fn depart(setting: &Setting, actor: &str, session: u64) -> Result<bool, Failure> {
    let site = find(&setting.directory)?;
    write(&site, |ledger| ledger.depart(actor, session))
}

pub fn integrity(setting: &Setting) -> Result<Vec<String>, Failure> {
    let site = find(&setting.directory)?;
    read(&site, |ledger| ledger.integrity())
}
