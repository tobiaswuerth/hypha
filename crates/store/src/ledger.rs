use core::cell::Cell;
use core::fmt::Display;
use core::time::Duration;
use std::path::Path;

use hypha_domain::answers::{Code, Failure};
use hypha_domain::kinds::Kind;
use hypha_domain::relations::Relation;
use hypha_domain::statuses::Status;
use hypha_domain::values::{Agent, Change, Checkpoint, Claim, Job, Lease, Link, Node, Operation, Run};
use rusqlite::types::Type;
use rusqlite::{
    CachedStatement, Connection, ErrorCode, OpenFlags, OptionalExtension, Params, Row, Transaction, TransactionBehavior,
};

use crate::BUSY_MILLISECONDS;

pub struct Ledger<'a> {
    transaction: Transaction<'a>,
    store: &'a Path,
    begun: i64,
    statements: Cell<usize>,
}

pub fn storage<E: Display>(path: &Path) -> impl Fn(E) -> Failure + '_ {
    move |error| Failure::new(Code::Storage, format!("{}: {error}", path.display()))
}

pub fn failed(store: &Path) -> impl Fn(rusqlite::Error) -> Failure + '_ {
    move |error| match error.sqlite_error_code() {
        Some(ErrorCode::DatabaseBusy) => stalled(store),
        Some(ErrorCode::NotADatabase | ErrorCode::DatabaseCorrupt) => told(
            store,
            &error,
            "the store cannot be read: restore it from a backup, or move it away and run hypha init in the project's \
             folder to start afresh",
        ),
        Some(ErrorCode::ReadOnly | ErrorCode::CannotOpen | ErrorCode::PermissionDenied) => told(
            store,
            &error,
            "check that you may read and write the store and its folder",
        ),
        _ => storage(store)(error),
    }
}

fn told(store: &Path, error: &rusqlite::Error, fix: &str) -> Failure {
    Failure::new(Code::Storage, format!("{}: {error}: {fix}", store.display()))
}

pub fn stalled(store: &Path) -> Failure {
    let message = format!(
        "{} stayed busy with other calls for {} s, so this call wrote nothing: try again",
        store.display(),
        BUSY_MILLISECONDS / 1_000
    );
    Failure::new(Code::Storage, message)
}

pub fn connect(store: &Path) -> Result<Connection, Failure> {
    let connection = Connection::open_with_flags(store, OpenFlags::SQLITE_OPEN_READ_WRITE).map_err(failed(store))?;
    connection
        .busy_timeout(Duration::from_millis(BUSY_MILLISECONDS))
        .map_err(failed(store))?;
    connection
        .pragma_update(None, "synchronous", "NORMAL")
        .map_err(failed(store))?;
    connection
        .pragma_update(None, "foreign_keys", true)
        .map_err(failed(store))?;
    Ok(connection)
}

pub fn begin<'a>(
    connection: &'a mut Connection,
    store: &'a Path,
    behavior: TransactionBehavior,
) -> Result<Ledger<'a>, Failure> {
    let transaction = connection.transaction_with_behavior(behavior).map_err(failed(store))?;
    let mut ledger = Ledger {
        transaction,
        store,
        begun: 0,
        statements: Cell::new(0),
    };
    ledger.begun = ledger.newest()?;
    Ok(ledger)
}

impl Ledger<'_> {
    #[must_use]
    pub const fn begun(&self) -> i64 {
        self.begun
    }

    #[must_use]
    pub fn statements(&self) -> usize {
        self.statements.get()
    }

    fn prepared(&self, sql: &str) -> Result<CachedStatement<'_>, Failure> {
        self.statements.set(self.statements.get() + 1);
        self.transaction.prepare_cached(sql).map_err(failed(self.store))
    }

    pub(crate) fn commit(self) -> Result<(), Failure> {
        self.transaction.commit().map_err(failed(self.store))
    }

    pub(crate) fn all<T, P: Params>(
        &self,
        sql: &str,
        params: P,
        map: impl FnMut(&Row<'_>) -> rusqlite::Result<T>,
    ) -> Result<Vec<T>, Failure> {
        let mut statement = self.prepared(sql)?;
        let rows = statement.query_map(params, map).map_err(failed(self.store))?;
        rows.collect::<rusqlite::Result<Vec<T>>>().map_err(failed(self.store))
    }

    pub(crate) fn one<T, P: Params>(
        &self,
        sql: &str,
        params: P,
        map: impl FnOnce(&Row<'_>) -> rusqlite::Result<T>,
    ) -> Result<Option<T>, Failure> {
        let mut statement = self.prepared(sql)?;
        statement.query_row(params, map).optional().map_err(failed(self.store))
    }

    pub(crate) fn run<P: Params>(&self, sql: &str, params: P) -> Result<usize, Failure> {
        let mut statement = self.prepared(sql)?;
        statement.execute(params).map_err(failed(self.store))
    }

    pub fn integrity(&self) -> Result<Vec<String>, Failure> {
        self.all("PRAGMA integrity_check", [], |row| row.get(0))
    }
}

pub fn decoded<T>(row: &Row<'_>, column: &str, named: fn(&str) -> Option<T>) -> rusqlite::Result<T> {
    let name: String = row.get(column)?;
    named(&name).ok_or_else(|| {
        let unknown = format!("the store holds the unknown {column} {name}: upgrade hypha");
        rusqlite::Error::FromSqlConversionFailure(usize::MAX, Type::Text, unknown.into())
    })
}

#[must_use]
pub const fn signed(value: u64) -> i64 {
    i64::from_ne_bytes(value.to_ne_bytes())
}

#[must_use]
pub const fn unsigned(value: i64) -> u64 {
    u64::from_ne_bytes(value.to_ne_bytes())
}

pub fn node(row: &Row<'_>) -> rusqlite::Result<Node> {
    let tags: String = row.get("tags")?;
    let refs: String = row.get("refs")?;
    let claim = Claim {
        owner: row.get("owner")?,
        session: unsigned(row.get("session")?),
        lease_until: row.get("lease_until")?,
        taken_at: row.get("claimed_at")?,
    };
    Ok(Node {
        id: row.get("id")?,
        kind: decoded(row, "kind", Kind::named)?,
        title: row.get("title")?,
        body: row.get("body")?,
        status: decoded(row, "status", Status::named)?,
        area: row.get("area")?,
        tags: tags.split_whitespace().map(str::to_owned).collect(),
        refs: refs
            .lines()
            .filter(|line| !line.is_empty())
            .map(str::to_owned)
            .collect(),
        criterion: row.get("criterion")?,
        recipient: row.get("recipient")?,
        priority: row.get("priority")?,
        author: row.get("author")?,
        created_at: row.get("created_at")?,
        created_seq: row.get("created_seq")?,
        updated_at: row.get("updated_at")?,
        version: row.get("version")?,
        review: row.get("review")?,
        fence: row.get("fence")?,
        claim: (!claim.owner.is_empty()).then_some(claim),
    })
}

pub fn link(row: &Row<'_>) -> rusqlite::Result<Link> {
    Ok(Link {
        source: row.get("source")?,
        target: row.get("target")?,
        relation: decoded(row, "relation", Relation::named)?,
        label: row.get("label")?,
        author: row.get("link_author")?,
        seq: row.get("seq")?,
    })
}

pub fn change(row: &Row<'_>) -> rusqlite::Result<Change> {
    Ok(Change {
        seq: row.get("seq")?,
        at: row.get("at")?,
        actor: row.get("actor")?,
        entity: row.get("entity")?,
        operation: decoded(row, "op", Operation::named)?,
        detail: row.get("detail")?,
    })
}

pub fn checkpoint(row: &Row<'_>) -> rusqlite::Result<Checkpoint> {
    Ok(Checkpoint {
        task: row.get("task")?,
        seq: row.get("seq")?,
        at: row.get("at")?,
        agent: row.get("agent")?,
        done: row.get("done")?,
        remaining: row.get("remaining")?,
        decisions: row.get("decisions")?,
        uncertain: row.get("uncertain")?,
        late: row.get("late")?,
    })
}

pub fn agent(row: &Row<'_>) -> rusqlite::Result<Agent> {
    Ok(Agent {
        name: row.get("name")?,
        seen: row.get("seen")?,
        last_at: row.get("last_at")?,
        session: unsigned(row.get("session")?),
    })
}

pub fn supervised(row: &Row<'_>) -> rusqlite::Result<Run> {
    Ok(Run {
        name: row.get("name")?,
        command: row.get("command")?,
        started_at: row.get("started_at")?,
        until: row.get("until")?,
        stop: row.get("stop")?,
    })
}

pub fn lease(row: &Row<'_>) -> rusqlite::Result<Lease> {
    Ok(Lease {
        name: row.get("name")?,
        owner: row.get("owner")?,
        until: row.get("until")?,
        seq: row.get("seq")?,
    })
}

pub fn job(row: &Row<'_>) -> rusqlite::Result<Job> {
    Ok(Job {
        n: row.get("n")?,
        name: row.get("name")?,
        profile: row.get("profile")?,
        node: row.get("node")?,
        started_at: row.get("started_at")?,
        ended_at: row.get("ended_at")?,
        ending: row.get("ending")?,
        result: row.get("result")?,
        started_seq: row.get("started_seq")?,
        ended_seq: row.get("ended_seq")?,
        ended_n: row.get("ended_n")?,
    })
}
