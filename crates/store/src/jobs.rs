use hypha_domain::answers::Failure;
use hypha_domain::values::Job;
use rusqlite::{Params, named_params};

use crate::ledger::{Ledger, job};
use crate::nodes::{FILTERED, Filter};

const START: &str = "INSERT INTO job (name, profile, node, started_at, started_seq)
  VALUES (:name, :profile, :node, :started_at, (SELECT coalesce(max(seq), 0) FROM change)) RETURNING n";

const END: &str = "UPDATE job SET ended_at = :ended_at, ending = :ending, result = :result,
  ended_seq = (SELECT coalesce(max(seq), 0) FROM change), ended_n = (SELECT max(n) FROM job)
  WHERE n = :n AND ended_at = 0";

const OF: &str = "SELECT * FROM job WHERE node = ?1 ORDER BY n";

const NUMBERED: &str = "SELECT * FROM job WHERE n = ?1";

const SINCE: &str = "SELECT count(*) FROM job WHERE started_at >= ?1 AND result != 'lost'";
const FROM: &str = "SELECT count(*) FROM job WHERE started_seq >= ?1 AND n > ?2 AND result != 'lost'";

const OVERVIEW: &str = "UPDATE job SET overview = 1 WHERE n = ?1";

const OVERVIEWED: &str = "SELECT coalesce(max(n), 0) FROM job WHERE overview = 1";

const RECENT: &str = "SELECT * FROM job ORDER BY n DESC LIMIT ?1";

const NEWEST: &str = "SELECT coalesce(max(n), 0) FROM job";

const LIVE: &str = "SELECT * FROM job WHERE name = ?1 AND ended_at = 0 ORDER BY n DESC LIMIT 1";

impl Ledger<'_> {
    pub fn start_job(&mut self, job: &Job) -> Result<i64, Failure> {
        let parameters = named_params! {
            ":name": job.name,
            ":profile": job.profile,
            ":node": job.node,
            ":started_at": job.started_at,
        };
        let n = self.one(START, parameters, |row| row.get(0))?;
        Ok(n.unwrap_or_default())
    }

    pub fn end_job(&mut self, job: &Job) -> Result<bool, Failure> {
        let parameters = named_params! {
            ":n": job.n,
            ":ended_at": job.ended_at,
            ":ending": job.ending,
            ":result": job.result,
        };
        Ok(self.run(END, parameters)? > 0)
    }

    pub fn jobs_of(&self, node: &str) -> Result<Vec<Job>, Failure> {
        self.all(OF, [node], job)
    }

    pub fn jobs_on(&self, filter: &Filter) -> Result<Vec<Job>, Failure> {
        let sql = format!("SELECT job.* FROM job JOIN node ON node.id = job.node WHERE {FILTERED} ORDER BY job.n");
        self.filtered(&sql, filter, &[], job)
    }

    pub fn numbered_job(&self, n: i64) -> Result<Option<Job>, Failure> {
        self.one(NUMBERED, [n], job)
    }

    pub fn jobs_since(&self, at: i64) -> Result<usize, Failure> {
        self.counted(SINCE, [at])
    }

    pub fn jobs_from(&self, seq: i64, after: i64) -> Result<usize, Failure> {
        self.counted(FROM, [seq, after])
    }

    pub fn overview_job(&self) -> Result<i64, Failure> {
        let newest: Option<i64> = self.one(OVERVIEWED, [], |row| row.get(0))?;
        Ok(newest.unwrap_or_default())
    }

    pub fn mark_overview(&mut self, n: i64) -> Result<bool, Failure> {
        Ok(self.run(OVERVIEW, [n])? > 0)
    }

    fn counted<P: Params>(&self, query: &str, from: P) -> Result<usize, Failure> {
        let count: Option<i64> = self.one(query, from, |row| row.get(0))?;
        Ok(usize::try_from(count.unwrap_or_default()).unwrap_or_default())
    }

    pub fn jobs_recent(&self, most: i64) -> Result<Vec<Job>, Failure> {
        self.all(RECENT, [most], job)
    }

    pub fn live_job(&self, name: &str) -> Result<Option<Job>, Failure> {
        Ok(self.all(LIVE, [name], job)?.into_iter().next())
    }

    pub fn newest_job(&self) -> Result<usize, Failure> {
        let newest: Option<i64> = self.one(NEWEST, [], |row| row.get(0))?;
        Ok(usize::try_from(newest.unwrap_or_default()).unwrap_or_default())
    }
}
