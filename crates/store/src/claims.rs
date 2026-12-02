use hypha_domain::answers::Failure;
use hypha_domain::ranking::{GRACE_SECONDS, live};
use hypha_domain::statuses::STATUSES;
use hypha_domain::values::{Checkpoint, Node};
use rusqlite::named_params;

use crate::ledger::{Ledger, checkpoint, node, signed};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Grab<'a> {
    pub task: &'a str,
    pub owner: &'a str,
    pub session: u64,
    pub now: i64,
    pub until: i64,
    pub force: bool,
}

const CLAIMED: &str = "SELECT node.* FROM node WHERE status = 'claimed' ORDER BY created_seq, n";

const CLAIMS: &str = "SELECT node.* FROM node WHERE status = 'claimed' AND owner = ?1 ORDER BY created_seq, n";

const RENEW: &str = "UPDATE node SET lease_until = max(lease_until, :until)
  WHERE status = 'claimed' AND owner = :owner AND session = :session";

const RENEW_TASK: &str = "UPDATE node SET lease_until = max(lease_until, :until)
  WHERE id = :task AND status = 'claimed' AND owner = :owner";

const CHECKPOINTS: &str = "SELECT * FROM checkpoint WHERE task = ?1 ORDER BY seq DESC";

const CHECKPOINT: &str = "INSERT INTO checkpoint (task, seq, at, agent, done, remaining, decisions, uncertain, late)
  VALUES (:task, :seq, :at, :agent, :done, :remaining, :decisions, :uncertain, :late) ON CONFLICT DO NOTHING";

impl Ledger<'_> {
    pub fn claims(&self, owner: &str) -> Result<Vec<Node>, Failure> {
        self.all(CLAIMS, [owner], node)
    }

    pub fn live_claims(&self, now: i64) -> Result<Vec<Node>, Failure> {
        let claimed = self.all(CLAIMED, [], node)?;
        Ok(claimed
            .into_iter()
            .filter(|task| task.claim.as_ref().is_some_and(|claim| live(claim, now)))
            .collect())
    }

    pub fn claim(&mut self, grab: &Grab<'_>) -> Result<Option<i64>, Failure> {
        let settled: Vec<String> = STATUSES
            .iter()
            .filter(|status| status.settled())
            .map(|status| format!("'{status}'"))
            .collect();
        let sql = format!(
            "UPDATE node SET status = 'claimed', owner = :owner, session = :session, fence = fence + 1,
              lease_until = :until, claimed_at = :now, updated_at = :now, version = version + 1
            WHERE id = :task AND kind = 'task'
              AND (status = 'open' OR (status = 'claimed' AND (:force OR lease_until + :grace <= :now)))
              AND NOT EXISTS (SELECT 1 FROM link JOIN node AS blocker ON blocker.id = link.source
                WHERE link.target = :task AND link.relation = 'blocks' AND blocker.status NOT IN ({}))
            RETURNING fence",
            settled.join(", ")
        );
        let parameters = named_params! {
            ":task": grab.task,
            ":owner": grab.owner,
            ":session": signed(grab.session),
            ":now": grab.now,
            ":until": grab.until,
            ":force": grab.force,
            ":grace": GRACE_SECONDS,
        };
        self.one(&sql, parameters, |row| row.get(0))
    }

    pub fn renew(&mut self, owner: &str, session: u64, until: i64) -> Result<usize, Failure> {
        self.run(
            RENEW,
            named_params! {":owner": owner, ":session": signed(session), ":until": until},
        )
    }

    pub fn renew_task(&mut self, task: &str, owner: &str, until: i64) -> Result<bool, Failure> {
        let renewed = self.run(
            RENEW_TASK,
            named_params! {":task": task, ":owner": owner, ":until": until},
        )?;
        Ok(renewed > 0)
    }

    pub fn checkpoints(&self, task: &str) -> Result<Vec<Checkpoint>, Failure> {
        self.all(CHECKPOINTS, [task], checkpoint)
    }

    pub fn insert_checkpoint(&mut self, checkpoint: &Checkpoint) -> Result<bool, Failure> {
        let parameters = named_params! {
            ":task": checkpoint.task,
            ":seq": checkpoint.seq,
            ":at": checkpoint.at,
            ":agent": checkpoint.agent,
            ":done": checkpoint.done,
            ":remaining": checkpoint.remaining,
            ":decisions": checkpoint.decisions,
            ":uncertain": checkpoint.uncertain,
            ":late": checkpoint.late,
        };
        let inserted = self.run(CHECKPOINT, parameters)?;
        Ok(inserted > 0)
    }
}
