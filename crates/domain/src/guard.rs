use crate::ago::{since, span};
use crate::ranking::live;
use crate::values::{Claim, Node};

pub const QUIET_SECONDS: i64 = 600;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Held {
    pub task: Node,
    pub saved: Option<i64>,
}

#[must_use]
pub fn edit(agent: &str, held: &[Held], now: i64) -> Option<String> {
    let claims: Vec<(&str, &Claim)> = held.iter().filter_map(claimed).collect();
    if claims.iter().any(|(_, claim)| live(claim, now)) {
        return None;
    }
    Some(match claims.first() {
        None => format!("{agent} holds no claimed task: take one with hypha next --claim before you edit"),
        Some((id, claim)) => format!(
            "the lease of {agent}'s claim on {id} ran out {}: hypha checkpoint --task {id} --done \"<what is done>\" \
             renews it, then edit",
            since(claim.lease_until, now)
        ),
    })
}

#[must_use]
pub fn stop(agent: &str, held: &[Held], now: i64) -> Option<String> {
    let quiet: Vec<String> = held.iter().filter_map(|held| quietly(agent, held, now)).collect();
    (!quiet.is_empty()).then(|| quiet.join("\n"))
}

fn claimed(held: &Held) -> Option<(&str, &Claim)> {
    Some((held.task.id.as_str(), held.task.claim.as_ref()?))
}

fn quietly(agent: &str, held: &Held, now: i64) -> Option<String> {
    let (id, claim) = claimed(held)?;
    let last = held.saved.map_or(claim.taken_at, |saved| saved.max(claim.taken_at));
    let quiet = now.saturating_sub(last);
    (quiet >= QUIET_SECONDS).then(|| {
        format!(
            "{agent} holds {id} \"{}\" with no checkpoint for {}: save where it stands with hypha checkpoint --task \
             {id} --done \"<what is done>\" --remaining \"<what remains>\", or finish it with hypha conclude --task \
             {id} --finding \"<what you found>\", before you stop",
            held.task.title,
            span(quiet)
        )
    })
}
