use hypha_domain::answers::Failure;
use hypha_domain::values::{Agent, Change, Lease};
use rusqlite::named_params;

use crate::ledger::{Ledger, agent, change, lease, signed};
use crate::nodes::{FILTERED, Filter};

const APPEND: &str = "INSERT INTO change (at, actor, entity, op, detail)
  VALUES (:at, :actor, :entity, :op, :detail) RETURNING seq";

const AFTER: &str = "SELECT * FROM change WHERE seq > ?1 ORDER BY seq";

const HISTORY: &str = "SELECT * FROM change WHERE entity = ?1 ORDER BY seq";

const NEWEST: &str = "SELECT coalesce(max(seq), 0) FROM change";

const AGENT: &str = "SELECT * FROM agent WHERE name = ?1";

const AGENTS: &str = "SELECT * FROM agent ORDER BY name";

const REGISTER: &str = "INSERT INTO agent (name, seen, last_at, session) VALUES (:name, :seen, :last_at, :session)
  ON CONFLICT DO NOTHING";

const RECORD: &str = "UPDATE agent SET last_at = :at, session = :session WHERE name = :name";

const ADVANCE: &str = "UPDATE agent SET seen = max(seen, :seen) WHERE name = :name";

const DEPART: &str = "UPDATE agent SET session = 0 WHERE name = :name AND session = :session";

const LEASE: &str = "SELECT * FROM lease WHERE name = ?1";

const TAKE: &str = "INSERT INTO lease (name, owner, until, seq) VALUES (:name, :owner, :until, :seq)
  ON CONFLICT (name) DO UPDATE SET owner = excluded.owner, until = excluded.until, seq = excluded.seq
  WHERE lease.until <= :now OR lease.owner = excluded.owner";

const RELEASE: &str = "UPDATE lease SET until = min(until, :now) WHERE name = :name AND owner = :owner";

const DROP: &str = "DELETE FROM lease WHERE name = :name AND owner = :owner";

impl Ledger<'_> {
    pub fn append(&mut self, change: &Change) -> Result<i64, Failure> {
        let parameters = named_params! {
            ":at": change.at,
            ":actor": change.actor,
            ":entity": change.entity,
            ":op": change.operation.name(),
            ":detail": change.detail,
        };
        let seq = self.one(APPEND, parameters, |row| row.get(0))?;
        Ok(seq.unwrap_or_default())
    }

    pub fn changes(&self, after: i64) -> Result<Vec<Change>, Failure> {
        self.all(AFTER, [after], change)
    }

    pub fn history(&self, entity: &str) -> Result<Vec<Change>, Failure> {
        self.all(HISTORY, [entity], change)
    }

    pub fn histories(&self, filter: &Filter) -> Result<Vec<Change>, Failure> {
        let sql = format!(
            "SELECT change.* FROM change JOIN node ON node.id = change.entity WHERE {FILTERED} ORDER BY change.seq"
        );
        self.filtered(&sql, filter, &[], change)
    }

    pub fn newest(&self) -> Result<i64, Failure> {
        let newest = self.one(NEWEST, [], |row| row.get(0))?;
        Ok(newest.unwrap_or_default())
    }

    pub fn agent(&self, name: &str) -> Result<Option<Agent>, Failure> {
        self.one(AGENT, [name], agent)
    }

    pub fn agents(&self) -> Result<Vec<Agent>, Failure> {
        self.all(AGENTS, [], agent)
    }

    pub fn register(&mut self, agent: &Agent) -> Result<bool, Failure> {
        let parameters = named_params! {
            ":name": agent.name,
            ":seen": agent.seen,
            ":last_at": agent.last_at,
            ":session": signed(agent.session),
        };
        Ok(self.run(REGISTER, parameters)? > 0)
    }

    pub fn record(&mut self, name: &str, session: u64, at: i64) -> Result<bool, Failure> {
        let parameters = named_params! {":name": name, ":session": signed(session), ":at": at};
        Ok(self.run(RECORD, parameters)? > 0)
    }

    pub fn advance(&mut self, name: &str, seen: i64) -> Result<bool, Failure> {
        Ok(self.run(ADVANCE, named_params! {":name": name, ":seen": seen})? > 0)
    }

    pub fn depart(&mut self, name: &str, session: u64) -> Result<bool, Failure> {
        let parameters = named_params! {":name": name, ":session": signed(session)};
        Ok(self.run(DEPART, parameters)? > 0)
    }

    pub fn lease(&self, name: &str) -> Result<Option<Lease>, Failure> {
        self.one(LEASE, [name], lease)
    }

    pub fn take_lease(&mut self, lease: &Lease, now: i64) -> Result<bool, Failure> {
        let parameters = named_params! {
            ":name": lease.name,
            ":owner": lease.owner,
            ":until": lease.until,
            ":seq": lease.seq,
            ":now": now,
        };
        Ok(self.run(TAKE, parameters)? > 0)
    }

    pub fn release_lease(&mut self, name: &str, owner: &str, now: i64) -> Result<bool, Failure> {
        Ok(self.run(RELEASE, named_params! {":name": name, ":owner": owner, ":now": now})? > 0)
    }

    pub fn drop_lease(&mut self, name: &str, owner: &str) -> Result<bool, Failure> {
        Ok(self.run(DROP, named_params! {":name": name, ":owner": owner})? > 0)
    }
}
