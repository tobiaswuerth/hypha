use std::collections::{BTreeMap, BTreeSet};
use std::ops::RangeInclusive;

use hypha_domain::answers::Failure;
use hypha_domain::kinds::Kind;
use hypha_domain::values::Node;

use crate::ledger::{Ledger, node};
use crate::nodes::{FILTERED, Filter};

pub const STOP_WORDS: [&str; 32] = [
    "a", "an", "and", "are", "as", "at", "be", "by", "do", "does", "for", "from", "has", "have", "how", "in", "is",
    "it", "its", "not", "of", "on", "or", "that", "the", "this", "to", "was", "what", "when", "why", "with",
];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Found {
    pub nodes: Vec<Node>,
    pub partial: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Similar {
    pub node: Node,
    pub strong: bool,
}

const TITLED: &str = "SELECT node.id FROM node_text JOIN node ON node.n = node_text.rowid
  WHERE node_text MATCH ?1";

const RANKED: &str = "SELECT node.* FROM node_text JOIN node ON node.n = node_text.rowid
  WHERE node_text MATCH ?1 ORDER BY bm25(node_text), node.n";

const MARKS: [RangeInclusive<char>; 5] = [
    '\u{300}'..='\u{36f}',
    '\u{1ab0}'..='\u{1aff}',
    '\u{1dc0}'..='\u{1dff}',
    '\u{20d0}'..='\u{20ff}',
    '\u{fe20}'..='\u{fe2f}',
];

#[must_use]
pub fn words(text: &str) -> Vec<String> {
    text.split(|character: char| !(character.is_alphanumeric() || mark(character)))
        .filter(|word| word.chars().any(char::is_alphanumeric))
        .map(str::to_lowercase)
        .collect()
}

fn mark(character: char) -> bool {
    MARKS.iter().any(|marks| marks.contains(&character))
}

fn quoted<'a>(words: impl IntoIterator<Item = &'a String>, joint: &str) -> String {
    let quoted: Vec<String> = words.into_iter().map(|word| format!("\"{word}\"*")).collect();
    quoted.join(joint)
}

impl Ledger<'_> {
    pub fn search(&self, text: &str, filter: &Filter) -> Result<Found, Failure> {
        let words = words(text);
        if words.is_empty() {
            return Ok(Found {
                nodes: Vec::new(),
                partial: false,
            });
        }
        let every = self.matching(&quoted(&words, " AND "), filter)?;
        if !every.is_empty() || words.len() == 1 {
            return Ok(Found {
                nodes: every,
                partial: false,
            });
        }
        let some = self.matching(&quoted(&words, " OR "), filter)?;
        Ok(Found {
            partial: !some.is_empty(),
            nodes: some,
        })
    }

    pub fn similar(&self, kind: Kind, title: &str) -> Result<Vec<Similar>, Failure> {
        let wanted: BTreeSet<String> = words(title)
            .into_iter()
            .filter(|word| !STOP_WORDS.contains(&word.as_str()))
            .collect();
        if wanted.is_empty() {
            return Ok(Vec::new());
        }
        let mut shared: BTreeMap<String, usize> = BTreeMap::new();
        for word in &wanted {
            let query = format!("title : {}", quoted([word], ""));
            for id in self.all(TITLED, [query], |row| row.get::<_, String>(0))? {
                *shared.entry(id).or_default() += 1;
            }
        }
        let query = format!("title : ({})", quoted(&wanted, " OR "));
        let ranked = self.all(RANKED, [query], node)?;
        Ok(ranked
            .into_iter()
            .filter_map(|node| {
                let count = shared.get(&node.id).copied().unwrap_or_default();
                let strong = node.kind == kind && count == wanted.len();
                (count * 2 >= wanted.len()).then_some(Similar { node, strong })
            })
            .collect())
    }

    fn matching(&self, query: &str, filter: &Filter) -> Result<Vec<Node>, Failure> {
        let sql = format!(
            "SELECT node.* FROM node_text JOIN node ON node.n = node_text.rowid
            WHERE node_text MATCH :query AND {FILTERED} ORDER BY bm25(node_text), node.n"
        );
        self.filtered(&sql, filter, &[(":query", &query)], node)
    }
}
