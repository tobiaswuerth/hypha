use std::path::Path;

use hypha_domain::answers::{Code, Failure};
use rusqlite::{Connection, TransactionBehavior};

use crate::ledger::failed;

pub const LAYOUT: [&str; 9] = [FIRST, SECOND, THIRD, FOURTH, FIFTH, SIXTH, SEVENTH, EIGHTH, NINTH];

const FIRST: &str = "
CREATE TABLE node (
  n INTEGER PRIMARY KEY, id TEXT NOT NULL UNIQUE, kind TEXT NOT NULL, title TEXT NOT NULL,
  body TEXT NOT NULL DEFAULT '', status TEXT NOT NULL, area TEXT NOT NULL DEFAULT '', tags TEXT NOT NULL DEFAULT '',
  refs TEXT NOT NULL DEFAULT '', criterion TEXT NOT NULL DEFAULT '', recipient TEXT NOT NULL DEFAULT '',
  priority INTEGER NOT NULL DEFAULT 2, author TEXT NOT NULL, created_at INTEGER NOT NULL,
  created_seq INTEGER NOT NULL, updated_at INTEGER NOT NULL, version INTEGER NOT NULL DEFAULT 1,
  review INTEGER NOT NULL DEFAULT 0, owner TEXT NOT NULL DEFAULT '', session INTEGER NOT NULL DEFAULT 0,
  fence INTEGER NOT NULL DEFAULT 0, lease_until INTEGER NOT NULL DEFAULT 0, claimed_at INTEGER NOT NULL DEFAULT 0
) STRICT;
CREATE INDEX node_kind ON node(kind, status);
CREATE TABLE link (source TEXT NOT NULL REFERENCES node(id), target TEXT NOT NULL REFERENCES node(id),
  relation TEXT NOT NULL, label TEXT NOT NULL DEFAULT '', author TEXT NOT NULL, seq INTEGER NOT NULL,
  PRIMARY KEY (source, target, relation)) STRICT;
CREATE INDEX link_target ON link(target, relation);
CREATE TABLE change (seq INTEGER PRIMARY KEY AUTOINCREMENT, at INTEGER NOT NULL, actor TEXT NOT NULL,
  entity TEXT NOT NULL, op TEXT NOT NULL, detail TEXT NOT NULL DEFAULT '') STRICT;
CREATE INDEX change_entity ON change(entity);
CREATE TABLE checkpoint (task TEXT NOT NULL REFERENCES node(id), seq INTEGER NOT NULL, at INTEGER NOT NULL,
  agent TEXT NOT NULL, done TEXT NOT NULL, remaining TEXT NOT NULL, decisions TEXT NOT NULL,
  uncertain TEXT NOT NULL, late INTEGER NOT NULL DEFAULT 0, PRIMARY KEY (task, seq)) STRICT;
CREATE TABLE agent (name TEXT PRIMARY KEY, seen INTEGER NOT NULL, last_at INTEGER NOT NULL,
  session INTEGER NOT NULL DEFAULT 0) STRICT;
CREATE TABLE lease (name TEXT PRIMARY KEY, owner TEXT NOT NULL, until INTEGER NOT NULL, seq INTEGER NOT NULL) STRICT;
CREATE VIRTUAL TABLE node_text USING fts5(title, body, content = 'node', content_rowid = 'n',
  tokenize = 'porter unicode61 remove_diacritics 2');
CREATE TRIGGER node_text_insert AFTER INSERT ON node BEGIN
  INSERT INTO node_text(rowid, title, body) VALUES (new.n, new.title, new.body); END;
CREATE TRIGGER node_text_update AFTER UPDATE OF title, body ON node BEGIN
  INSERT INTO node_text(node_text, rowid, title, body) VALUES ('delete', old.n, old.title, old.body);
  INSERT INTO node_text(rowid, title, body) VALUES (new.n, new.title, new.body); END;
";

const SECOND: &str = "
CREATE TABLE run (name TEXT PRIMARY KEY, command TEXT NOT NULL, started_at INTEGER NOT NULL, until INTEGER NOT NULL,
  stop INTEGER NOT NULL DEFAULT 0) STRICT;
";

const THIRD: &str = "
CREATE TABLE job (n INTEGER PRIMARY KEY, name TEXT NOT NULL, profile TEXT NOT NULL, node TEXT NOT NULL DEFAULT '',
  started_at INTEGER NOT NULL, ended_at INTEGER NOT NULL DEFAULT 0, ending TEXT NOT NULL DEFAULT '',
  result TEXT NOT NULL DEFAULT '') STRICT;
CREATE INDEX job_node ON job(node);
";

const FOURTH: &str = "
CREATE TABLE setting (name TEXT PRIMARY KEY, value TEXT NOT NULL) STRICT;
";

const FIFTH: &str = "
ALTER TABLE run ADD COLUMN pid INTEGER NOT NULL DEFAULT 0;
";

const SIXTH: &str = "
CREATE TABLE proof (goal TEXT PRIMARY KEY REFERENCES node(id), command TEXT NOT NULL, seq INTEGER NOT NULL DEFAULT 0,
  at INTEGER NOT NULL DEFAULT 0, passed INTEGER NOT NULL DEFAULT 0, said TEXT NOT NULL DEFAULT '') STRICT;
";

const SEVENTH: &str = "
ALTER TABLE job ADD COLUMN ended_seq INTEGER NOT NULL DEFAULT 0;
ALTER TABLE job ADD COLUMN ended_n INTEGER NOT NULL DEFAULT 0;
UPDATE job SET ended_seq = (SELECT coalesce(max(seq), 0) FROM change WHERE change.at <= job.ended_at),
  ended_n = (SELECT max(other.n) FROM job AS other WHERE other.started_at <= job.ended_at)
  WHERE ended_at > 0;
";

const EIGHTH: &str = "
ALTER TABLE job ADD COLUMN started_seq INTEGER NOT NULL DEFAULT 0;
UPDATE job SET started_seq = (SELECT coalesce(max(seq), 0) FROM change WHERE change.at < job.started_at);
";

const NINTH: &str = "
ALTER TABLE job ADD COLUMN overview INTEGER NOT NULL DEFAULT 0;
";

pub fn migrate(connection: &mut Connection, store: &Path) -> Result<(), Failure> {
    let known = i64::try_from(LAYOUT.len()).unwrap_or(i64::MAX);
    if version(connection, store)? == known {
        return Ok(());
    }
    let transaction = connection
        .transaction_with_behavior(TransactionBehavior::Immediate)
        .map_err(failed(store))?;
    let applied = version(&transaction, store)?;
    if applied > known {
        let message = format!(
            "{}: the store was written by a newer hypha (layout {applied}, this one knows {known}): upgrade hypha",
            store.display()
        );
        return Err(Failure::new(Code::Storage, message));
    }
    for step in LAYOUT.iter().skip(usize::try_from(applied).unwrap_or_default()) {
        transaction.execute_batch(step).map_err(failed(store))?;
    }
    transaction
        .pragma_update(None, "user_version", known)
        .map_err(failed(store))?;
    transaction.commit().map_err(failed(store))
}

fn version(connection: &Connection, store: &Path) -> Result<i64, Failure> {
    connection
        .pragma_query_value(None, "user_version", |row| row.get(0))
        .map_err(failed(store))
}
