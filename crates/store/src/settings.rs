use hypha_domain::answers::Failure;
use rusqlite::named_params;

use crate::ledger::Ledger;

const ALL: &str = "SELECT name, value FROM setting ORDER BY name";

const SET: &str = "INSERT INTO setting (name, value) VALUES (:name, :value)
  ON CONFLICT (name) DO UPDATE SET value = excluded.value";

const UNSET: &str = "DELETE FROM setting WHERE name = :name";

impl Ledger<'_> {
    pub fn settings(&self) -> Result<Vec<(String, String)>, Failure> {
        self.all(ALL, [], |row| Ok((row.get(0)?, row.get(1)?)))
    }

    pub fn set(&mut self, name: &str, value: &str) -> Result<(), Failure> {
        self.run(SET, named_params! {":name": name, ":value": value})?;
        Ok(())
    }

    pub fn unset(&mut self, name: &str) -> Result<(), Failure> {
        self.run(UNSET, named_params! {":name": name})?;
        Ok(())
    }
}
