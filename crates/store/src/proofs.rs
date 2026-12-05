use hypha_domain::answers::Failure;
use hypha_domain::proofs::Proof;
use rusqlite::{Row, named_params};

use crate::ledger::Ledger;

const SET: &str = "INSERT INTO proof (goal, command) VALUES (:goal, :command)
  ON CONFLICT (goal) DO UPDATE SET command = excluded.command, seq = 0, at = 0, passed = 0, said = ''";

const ALL: &str = "SELECT * FROM proof ORDER BY goal";

const ONE: &str = "SELECT * FROM proof WHERE goal = ?1";

const BEGIN: &str = "UPDATE proof SET seq = :seq, at = :at, passed = 0, said = ''
  WHERE goal = :goal AND command = :command";

const END: &str = "UPDATE proof SET passed = :passed, said = :said WHERE goal = :goal AND command = :command";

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

    pub fn begin_proof(&mut self, goal: &str, command: &str, seq: i64, at: i64) -> Result<(), Failure> {
        let parameters = named_params! {":goal": goal, ":command": command, ":seq": seq, ":at": at};
        self.run(BEGIN, parameters)?;
        Ok(())
    }

    pub fn end_proof(&mut self, goal: &str, command: &str, passed: bool, said: &str) -> Result<bool, Failure> {
        let parameters = named_params! {":goal": goal, ":command": command, ":passed": passed, ":said": said};
        Ok(self.run(END, parameters)? > 0)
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
