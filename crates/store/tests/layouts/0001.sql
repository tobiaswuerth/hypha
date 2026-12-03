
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
