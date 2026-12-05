use hypha_domain::answers::Failure;
use hypha_domain::proofs::Proof;
use rusqlite::{Row, named_params};

use crate::ledger::Ledger;

const SET: &str = "INSERT INTO proof (goal, command) VALUES (:goal, :command)
  ON CONFLICT (goal) DO UPDATE SET command = excluded.command, seq = 0, at = 0, passed = 0, said = ''";

const ALL: &str = "SELECT * FROM proof ORDER BY goal";

const ONE: &str = "SELECT * FROM proof WHERE goal = ?1";

const RECORD: &str = "UPDATE proof SET seq = :seq, at = :at, passed = :passed, said = :said
  WHERE goal = :goal AND command = :command";

impl Ledger<'_> {
    pub fn set_check(&mut self, goal: &str, command: &str) -> Result<(), Failure> {
        self.run(SET, named_params! {":goal": goal, ":command": command})?;
        Ok(())
    }

    pub fn proofs(&self) -> Result<Vec<Proof>, Failure> {
        self.all(ALL, [], proof)
    }

    pub fn proof(&self, goal: &str) -> Result<Option<Proof>, Failure> {
        self.one(ONE, [goal], proof)
    }

    pub fn record_proof(&mut self, ran: &Proof) -> Result<bool, Failure> {
        let parameters = named_params! {
            ":goal": ran.goal,
            ":command": ran.command,
            ":seq": ran.seq,
            ":at": ran.at,
            ":passed": ran.passed,
            ":said": ran.said,
        };
        Ok(self.run(RECORD, parameters)? > 0)
    }
}

fn proof(row: &Row<'_>) -> rusqlite::Result<Proof> {
    Ok(Proof {
        goal: row.get("goal")?,
        command: row.get("command")?,
        seq: row.get("seq")?,
        at: row.get("at")?,
        passed: row.get("passed")?,
        said: row.get("said")?,
    })
}
