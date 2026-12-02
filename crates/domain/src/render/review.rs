use crate::audit::{Concern, TROUBLES, Trouble};
use crate::render::lists::{DOT, cut, number, section};

pub const MOST_REVIEW: usize = 5;
pub const NOTHING_TO_REVIEW: &str = "nothing to review: no marks, gaps, contradictions or stale claims";
pub const AGAIN: &str = "hypha review again once these are handled";

#[must_use]
pub fn review(concerns: &[Concern]) -> String {
    if concerns.is_empty() {
        return format!("{NOTHING_TO_REVIEW}\n");
    }
    let mut text = format!(
        "review: {}, most urgent first\n",
        number(concerns.len(), "thing to look at", "things to look at")
    );
    for trouble in TROUBLES {
        let lines: Vec<String> = concerns
            .iter()
            .filter(|concern| concern.trouble == trouble)
            .map(|concern| format!("{}: {}", concern.subject, concern.command))
            .collect();
        if lines.is_empty() {
            continue;
        }
        let mut rows = vec![trouble.counted(lines.len())];
        rows.extend(cut(&lines, MOST_REVIEW, AGAIN));
        text.push_str(&section(trouble.label(), &rows));
    }
    text
}

#[must_use]
pub fn attention(concerns: &[Concern]) -> Option<String> {
    let parts: Vec<String> = TROUBLES
        .into_iter()
        .filter_map(|trouble| {
            let subjects: Vec<&str> = concerns
                .iter()
                .filter(|concern| concern.trouble == trouble)
                .map(|concern| concern.subject.as_str())
                .collect();
            let count = trouble.counted(subjects.len());
            match (subjects.is_empty(), trouble) {
                (true, _) => None,
                (false, Trouble::Stale) => Some(format!("{count} ({})", subjects.join(", "))),
                (false, _) => Some(count),
            }
        })
        .collect();
    if parts.is_empty() {
        return None;
    }
    Some(section(
        "ATTENTION",
        &[format!("{}: hypha review lists them", parts.join(DOT))],
    ))
}
