use crate::policy::{KEYS, Policy};
use crate::render::lists::{DOT, section};

pub const CHANGE: &str =
    "hypha policy --set <key>=<value> changes a limit, hypha policy --reset <key> returns it to its default";

#[must_use]
pub fn listed(policy: &Policy) -> String {
    let lines: Vec<String> = KEYS
        .iter()
        .map(|key| {
            let limit = key.limit();
            format!(
                "{} {} {}{DOT}default {}{DOT}{} to {}{DOT}{}",
                limit.name,
                policy.get(*key),
                limit.unit.name(),
                limit.usual(),
                limit.least,
                limit.most,
                limit.summary
            )
        })
        .collect();
    section("POLICY", &lines) + &section("CHANGE", &[CHANGE.to_owned()])
}
