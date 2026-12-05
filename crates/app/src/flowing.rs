use hypha_domain::answers::Failure;
use hypha_domain::drive::{Drive, drive};
use hypha_domain::flow::{Flow, Intervals, Setup, flow};
use hypha_domain::history::{Stats, history};
use hypha_domain::playbook::Shelved;
use hypha_domain::policy::{Policy, policy};
use hypha_domain::profiles::PROFILES;
use hypha_store::{find, read};

use crate::playbooks::shelf;
use crate::roles::role_of;
use crate::runs::BEAT_MILLISECONDS;
use crate::{MCP_LEASE_SECONDS, Setting};

pub const MOST_HISTORY: i64 = 1_000;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Flowing {
    pub flow: Flow,
    pub stats: Stats,
    pub policy: Policy,
    pub drive: Drive,
    pub spent: usize,
    pub playbooks: Vec<Shelved>,
}

pub fn flowing(setting: &Setting, now: i64, beat_seconds: u64) -> Result<Flowing, Failure> {
    let site = find(&setting.directory)?;
    let playbooks = shelf(&setting.home)?;
    let intervals = Intervals {
        beat_seconds: usize::try_from(beat_seconds).unwrap_or(usize::MAX),
        run_beat_milliseconds: usize::try_from(BEAT_MILLISECONDS).unwrap_or(usize::MAX),
        claim_seconds: usize::try_from(MCP_LEASE_SECONDS).unwrap_or(usize::MAX),
    };
    read(&site, |ledger| {
        let settings = ledger.settings()?;
        let (driving, rules) = (drive(&settings), policy(&settings));
        let mut played = Vec::new();
        for each in &PROFILES {
            played.push(role_of(&site, each.name)?);
        }
        let live: Vec<String> = ledger.runs(now)?.into_iter().map(|run| run.name).collect();
        let jobs = ledger.jobs_recent(MOST_HISTORY)?;
        let setup = Setup {
            policy: &rules,
            drive: &driving,
            roles: &played,
            intervals,
        };
        Ok(Flowing {
            flow: flow(&setup),
            stats: history(&jobs, &live),
            spent: ledger.jobs_since(driving.since)?,
            policy: rules,
            drive: driving,
            playbooks,
        })
    })
}
