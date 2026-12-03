use hypha_domain::answers::Failure;
use hypha_domain::values::Run;
use rusqlite::named_params;

use crate::ledger::{Ledger, supervised};

const START: &str = "INSERT INTO run (name, command, started_at, until, stop)
  VALUES (:name, :command, :started_at, :until, 0)
  ON CONFLICT (name) DO UPDATE SET command = excluded.command, started_at = excluded.started_at,
    until = excluded.until, stop = 0
  WHERE run.until <= :now";

const BEAT: &str = "UPDATE run SET until = max(until, :until) WHERE name = :name RETURNING stop";

const STOP: &str = "UPDATE run SET stop = 1 WHERE name = :name AND until > :now";

const END: &str = "DELETE FROM run WHERE name = :name";

const RUNS: &str = "SELECT * FROM run WHERE until > ?1 ORDER BY name";

impl Ledger<'_> {
    pub fn start_run(&mut self, run: &Run, now: i64) -> Result<bool, Failure> {
        let parameters = named_params! {
            ":name": run.name,
            ":command": run.command,
            ":started_at": run.started_at,
            ":until": run.until,
            ":now": now,
        };
        Ok(self.run(START, parameters)? > 0)
    }

    pub fn beat_run(&mut self, name: &str, until: i64) -> Result<Option<bool>, Failure> {
        self.one(BEAT, named_params! {":name": name, ":until": until}, |row| row.get(0))
    }

    pub fn stop_run(&mut self, name: &str, now: i64) -> Result<bool, Failure> {
        Ok(self.run(STOP, named_params! {":name": name, ":now": now})? > 0)
    }

    pub fn end_run(&mut self, name: &str) -> Result<bool, Failure> {
        Ok(self.run(END, named_params! {":name": name})? > 0)
    }

    pub fn runs(&self, now: i64) -> Result<Vec<Run>, Failure> {
        self.all(RUNS, [now], supervised)
    }
}
