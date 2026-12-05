use std::path::Path;

use hypha_domain::answers::Failure;
use hypha_store::{find, read};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Spawned {
    pub pid: u32,
    pub parent: u32,
    pub name: String,
    pub seconds: u64,
}

#[must_use]
pub fn descendants(root: u32, all: &[Spawned]) -> Vec<Spawned> {
    let mut found: Vec<Spawned> = all.iter().filter(|one| one.pid == root).cloned().collect();
    let mut next = 0;
    while let Some(parent) = found.get(next).map(|one| one.pid) {
        let mut children: Vec<Spawned> = all
            .iter()
            .filter(|one| one.parent == parent && !found.iter().any(|seen| seen.pid == one.pid))
            .cloned()
            .collect();
        children.sort_by_key(|one| one.pid);
        found.extend(children);
        next += 1;
    }
    found
}

pub fn processes(directory: &Path, job: i64, now: i64, list: fn(u32) -> Vec<Spawned>) -> Result<Vec<Spawned>, Failure> {
    let site = find(directory)?;
    let pid = read(&site, |ledger| match ledger.numbered_job(job)? {
        Some(running) if running.ended_at == 0 => ledger.run_pid(&running.name, now),
        _ => Ok(0),
    })?;
    Ok(if pid == 0 { Vec::new() } else { list(pid) })
}
