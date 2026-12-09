use std::path::Path;
use std::sync::{Arc, Mutex, PoisonError};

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
    while let Some((parent, age)) = found.get(next).map(|one| (one.pid, one.seconds)) {
        let mut children: Vec<Spawned> = all
            .iter()
            .filter(|one| one.parent == parent && one.seconds <= age && !found.iter().any(|seen| seen.pid == one.pid))
            .cloned()
            .collect();
        children.sort_by_key(|one| one.pid);
        found.extend(children);
        next += 1;
    }
    found
}

pub const CENSUS_SECONDS: i64 = 2;

type Taken = Option<(i64, Vec<Spawned>)>;

#[derive(Debug, Clone, Default)]
pub struct Census(Arc<Mutex<Taken>>);

impl Census {
    fn within(&self, now: i64, list: fn() -> Vec<Spawned>) -> Vec<Spawned> {
        let mut taken = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        let fresh = taken.as_ref().filter(|(at, _)| {
            now.checked_sub(*at)
                .is_some_and(|age| (0..CENSUS_SECONDS).contains(&age))
        });
        if let Some((_, all)) = fresh {
            return all.clone();
        }
        let all = list();
        *taken = Some((now, all.clone()));
        all
    }
}

pub fn processes(
    directory: &Path,
    job: i64,
    now: i64,
    census: &Census,
    list: fn() -> Vec<Spawned>,
) -> Result<Vec<Spawned>, Failure> {
    let site = find(directory)?;
    let pid = read(&site, |ledger| match ledger.numbered_job(job)? {
        Some(running) if running.ended_at == 0 => ledger.run_pid(&running.name, now),
        _ => Ok(0),
    })?;
    Ok(if pid == 0 {
        Vec::new()
    } else {
        descendants(pid, &census.within(now, list))
    })
}
