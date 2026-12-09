use hypha_domain::answers::Failure;
use hypha_domain::kinds::Kind;
use hypha_domain::relations::Relation;
use hypha_domain::statuses::Status;
use hypha_domain::values::Node;
use rusqlite::{Row, ToSql, named_params};

use crate::ledger::{Ledger, node, signed};

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Filter {
    pub kind: Option<Kind>,
    pub status: Option<Status>,
    pub area: Option<String>,
    pub owner: Option<String>,
    pub author: Option<String>,
    pub recipient: Option<String>,
    pub linked: Option<String>,
    pub relation: Option<Relation>,
    pub since: Option<i64>,
}

pub const FILTERED: &str = "(:kind IS NULL OR node.kind = :kind)
  AND (:status IS NULL OR node.status = :status)
  AND (:area IS NULL OR node.area = :area OR substr(node.area, 1, length(:area) + 1) = :area || '/')
  AND (:owner IS NULL OR node.owner = :owner)
  AND (:author IS NULL OR node.author = :author)
  AND (:recipient IS NULL OR node.recipient = :recipient)
  AND ((:linked IS NULL AND :relation IS NULL) OR EXISTS (SELECT 1 FROM link
    WHERE (:relation IS NULL OR link.relation = :relation)
    AND ((link.source = node.id AND (:linked IS NULL OR link.target = :linked))
      OR (link.target = node.id AND (:linked IS NULL OR link.source = :linked)))))
  AND (:since IS NULL OR EXISTS (SELECT 1 FROM change WHERE change.entity = node.id AND change.seq > :since))";

const AREAS: &str = "SELECT DISTINCT area FROM node WHERE area <> '' ORDER BY area";

const INSERT: &str = "INSERT INTO node (id, kind, title, body, status, area, tags, refs, criterion, recipient,
  priority, author, created_at, created_seq, updated_at, version, review, owner, session, fence, lease_until,
  claimed_at)
  VALUES (:id, :kind, :title, :body, :status, :area, :tags, :refs, :criterion, :recipient, :priority, :author,
  :created_at, :created_seq, :updated_at, :version, :review, :owner, :session, :fence, :lease_until, :claimed_at)
  ON CONFLICT DO NOTHING";

const FIELDS: &str = "UPDATE node SET title = :title, body = :body, criterion = :criterion, area = :area,
  tags = :tags, refs = :refs, recipient = :recipient, priority = :priority, updated_at = :at,
  version = version + 1 WHERE id = :id";

const STATUS: &str = "UPDATE node SET status = :status, owner = '', session = 0, lease_until = 0, claimed_at = 0,
  updated_at = :at, version = version + 1 WHERE id = :id";

const REVIEW: &str = "UPDATE node SET review = :review, updated_at = :at, version = version + 1
  WHERE id = :id AND review <> :review";

const MARK: &str = "WITH RECURSIVE deriving(id) AS (
    SELECT source FROM link WHERE target = :id AND relation = 'derived_from' AND source <> :except
    UNION
    SELECT link.source FROM link JOIN deriving ON link.target = deriving.id
    WHERE link.relation = 'derived_from' AND link.source <> :except
  ),
  affected(id) AS (
    SELECT id FROM deriving
    UNION
    SELECT target FROM link WHERE source = :id AND relation IN ('answers', 'supports', 'opposes')
  )
  UPDATE node SET review = 1, updated_at = :at, version = version + 1
  WHERE id IN (SELECT id FROM affected) AND id <> :id AND id <> :except
  RETURNING id";

impl Ledger<'_> {
    pub fn node(&self, id: &str) -> Result<Option<Node>, Failure> {
        self.one("SELECT node.* FROM node WHERE id = ?1", [id], node)
    }

    pub fn nodes(&self, filter: &Filter) -> Result<Vec<Node>, Failure> {
        let sql = format!("SELECT node.* FROM node WHERE {FILTERED} ORDER BY node.created_seq DESC, node.n DESC");
        self.filtered(&sql, filter, &[], node)
    }

    pub fn areas(&self) -> Result<Vec<String>, Failure> {
        self.all(AREAS, [], |row| row.get(0))
    }

    pub(crate) fn filtered<T>(
        &self,
        sql: &str,
        filter: &Filter,
        more: &[(&str, &dyn ToSql)],
        map: impl FnMut(&Row<'_>) -> rusqlite::Result<T>,
    ) -> Result<Vec<T>, Failure> {
        let kind = filter.kind.map(Kind::name);
        let status = filter.status.map(Status::name);
        let relation = filter.relation.map(Relation::name);
        let mut bound: Vec<(&str, &dyn ToSql)> = vec![
            (":kind", &kind),
            (":status", &status),
            (":area", &filter.area),
            (":owner", &filter.owner),
            (":author", &filter.author),
            (":recipient", &filter.recipient),
            (":linked", &filter.linked),
            (":relation", &relation),
            (":since", &filter.since),
        ];
        bound.extend_from_slice(more);
        self.all(sql, bound.as_slice(), map)
    }

    pub fn insert_node(&mut self, node: &Node) -> Result<bool, Failure> {
        let claim = node.claim.as_ref();
        let parameters = named_params! {
            ":id": node.id,
            ":kind": node.kind.name(),
            ":title": node.title,
            ":body": node.body,
            ":status": node.status.name(),
            ":area": node.area,
            ":tags": node.tags.join(" "),
            ":refs": node.refs.join("\n"),
            ":criterion": node.criterion,
            ":recipient": node.recipient,
            ":priority": node.priority,
            ":author": node.author,
            ":created_at": node.created_at,
            ":created_seq": node.created_seq,
            ":updated_at": node.updated_at,
            ":version": node.version,
            ":review": node.review,
            ":owner": claim.map_or("", |claim| claim.owner.as_str()),
            ":session": signed(claim.map_or(0, |claim| claim.session)),
            ":fence": node.fence,
            ":lease_until": claim.map_or(0, |claim| claim.lease_until),
            ":claimed_at": claim.map_or(0, |claim| claim.taken_at),
        };
        let inserted = self.run(INSERT, parameters)?;
        Ok(inserted > 0)
    }

    pub fn set_fields(&mut self, node: &Node) -> Result<bool, Failure> {
        let parameters = named_params! {
            ":id": node.id,
            ":title": node.title,
            ":body": node.body,
            ":criterion": node.criterion,
            ":area": node.area,
            ":tags": node.tags.join(" "),
            ":refs": node.refs.join("\n"),
            ":recipient": node.recipient,
            ":priority": node.priority,
            ":at": node.updated_at,
        };
        let changed = self.run(FIELDS, parameters)?;
        Ok(changed > 0)
    }

    pub fn set_status(&mut self, id: &str, status: Status, at: i64) -> Result<bool, Failure> {
        let changed = self.run(STATUS, named_params! {":id": id, ":status": status.name(), ":at": at})?;
        Ok(changed > 0)
    }

    pub fn set_review(&mut self, id: &str, review: bool, at: i64) -> Result<bool, Failure> {
        let changed = self.run(REVIEW, named_params! {":id": id, ":review": review, ":at": at})?;
        Ok(changed > 0)
    }

    pub fn mark_review(&mut self, id: &str, except: Option<&str>, at: i64) -> Result<Vec<String>, Failure> {
        let parameters = named_params! {":id": id, ":except": except.unwrap_or_default(), ":at": at};
        let mut marked: Vec<String> = self.all(MARK, parameters, |row| row.get(0))?;
        marked.sort_unstable();
        Ok(marked)
    }
}
