use std::collections::BTreeMap;

use crate::fields::MOST_TITLE_CHARS;
use crate::kinds::Kind;

pub const LABEL_WIDTH: usize = 9;
pub const DOT: &str = " · ";
pub const BAR: &str = " | ";

#[must_use]
pub fn more(hidden: usize, call: &str) -> String {
    format!("{hidden} more: {call}")
}

#[must_use]
pub fn cut(lines: &[String], most: usize, call: &str) -> Vec<String> {
    let hidden = lines.len().saturating_sub(most);
    let kept = lines.iter().take(most).cloned();
    kept.chain((hidden > 0).then(|| more(hidden, call))).collect()
}

#[must_use]
pub fn brief(text: &str, call: &str) -> String {
    let text = text.trim();
    let first = text.lines().next().unwrap_or_default();
    let kept: String = first.chars().take(MOST_TITLE_CHARS).collect();
    if kept.len() == text.len() {
        return kept;
    }
    format!("{}… ({call})", kept.trim_end())
}

#[must_use]
pub fn section(label: &str, lines: &[String]) -> String {
    let indent = " ".repeat(label.chars().count().max(LABEL_WIDTH) + 2);
    let rows: Vec<String> = lines
        .iter()
        .enumerate()
        .map(|(index, line)| {
            if index == 0 {
                format!("{label:<LABEL_WIDTH$}  {line}")
            } else {
                format!("{indent}{line}")
            }
        })
        .collect();
    if rows.is_empty() {
        return format!("{label}\n");
    }
    rows.join("\n") + "\n"
}

#[must_use]
pub fn number(count: usize, one: &str, many: &str) -> String {
    let noun = if count == 1 { one } else { many };
    format!("{count} {noun}")
}

#[must_use]
pub fn tally(kinds: &[Kind]) -> String {
    let mut counts: BTreeMap<Kind, usize> = BTreeMap::new();
    for kind in kinds {
        *counts.entry(*kind).or_default() += 1;
    }
    let parts: Vec<String> = counts
        .into_iter()
        .map(|(kind, count)| number(count, kind.name(), kind.plural()))
        .collect();
    parts.join(", ")
}

#[must_use]
pub fn one_line(text: &str, most: usize) -> String {
    let flat = text.split_whitespace().collect::<Vec<&str>>().join(" ");
    if flat.chars().count() <= most {
        return flat;
    }
    let kept: String = flat.chars().take(most).collect();
    format!("{}…", kept.trim_end())
}
