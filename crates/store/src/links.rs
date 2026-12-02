use hypha_domain::answers::Failure;
use hypha_domain::relations::Relation;
use hypha_domain::values::{Link, Node};
use rusqlite::named_params;

use crate::ledger::{Ledger, link, node};

const LINKED: &str = "SELECT node.*, link.source, link.target, link.relation, link.label,
  link.author AS link_author, link.seq
  FROM link JOIN node ON node.id = CASE WHEN link.source = ?1 THEN link.target ELSE link.source END
  WHERE link.source = ?1 OR link.target = ?1
  ORDER BY link.seq, link.source, link.target, link.relation";

const RELATED: &str = "SELECT source, target, relation, label, author AS link_author, seq FROM link
  WHERE relation = ?1 ORDER BY seq, source, target";

const BLOCKERS: &str = "SELECT node.* FROM link JOIN node ON node.id = link.source
  WHERE link.target = ?1 AND link.relation = 'blocks' ORDER BY link.seq, link.source";

const BLOCKS: &str = "SELECT node.*, link.source, link.target, link.relation, link.label,
  link.author AS link_author, link.seq
  FROM link JOIN node ON node.id = link.source
  WHERE link.relation = 'blocks' ORDER BY link.seq, link.source, link.target";

const INSERT: &str = "INSERT INTO link (source, target, relation, label, author, seq)
  VALUES (:source, :target, :relation, :label, :author, :seq) ON CONFLICT DO NOTHING";

const DELETE: &str = "DELETE FROM link WHERE source = :source AND target = :target AND relation = :relation";

impl Ledger<'_> {
    pub fn links(&self, id: &str) -> Result<Vec<(Link, Node)>, Failure> {
        self.all(LINKED, [id], |row| Ok((link(row)?, node(row)?)))
    }

    pub fn links_by(&self, relation: Relation) -> Result<Vec<Link>, Failure> {
        self.all(RELATED, [relation.name()], link)
    }

    pub fn blockers(&self, task: &str) -> Result<Vec<Node>, Failure> {
        self.all(BLOCKERS, [task], node)
    }

    pub fn blocks(&self) -> Result<Vec<(Link, Node)>, Failure> {
        self.all(BLOCKS, [], |row| Ok((link(row)?, node(row)?)))
    }

    pub fn insert_link(&mut self, link: &Link) -> Result<bool, Failure> {
        let parameters = named_params! {
            ":source": link.source,
            ":target": link.target,
            ":relation": link.relation.name(),
            ":label": link.label,
            ":author": link.author,
            ":seq": link.seq,
        };
        let inserted = self.run(INSERT, parameters)?;
        Ok(inserted > 0)
    }

    pub fn delete_link(&mut self, link: &Link) -> Result<bool, Failure> {
        let parameters = named_params! {
            ":source": link.source,
            ":target": link.target,
            ":relation": link.relation.name(),
        };
        let deleted = self.run(DELETE, parameters)?;
        Ok(deleted > 0)
    }
}
