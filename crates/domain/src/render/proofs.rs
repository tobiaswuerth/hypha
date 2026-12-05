use crate::ago::since;
use crate::proofs::{Proof, started};

#[must_use]
pub fn told(proof: &Proof, now: i64) -> String {
    let named = format!("check `{}`", proof.command);
    if proof.at == 0 {
        return format!("{named} not run yet");
    }
    if started(proof) {
        return format!("{named} started {}, no outcome yet", since(proof.at, now));
    }
    if proof.passed {
        return format!("{named} passed {}", since(proof.at, now));
    }
    format!("{named} failed {}: {}", since(proof.at, now), proof.said)
}

#[must_use]
pub fn held_back(goal: &str, command: &str) -> String {
    format!(
        "{goal} has a check, so Hypha marks it met once `{command}` passes: add a finding with what should make it \
         pass, and Hypha runs the check after the next change"
    )
}

#[must_use]
pub fn only_human() -> String {
    "only the human sets the check of a goal: an agent says in a finding which command would show it".to_owned()
}

#[must_use]
pub fn not_a_goal(kind: &str) -> String {
    format!("a {kind} takes no --check: only a goal does, with the command whose exit code 0 shows it is reached")
}

#[must_use]
pub fn set(command: &str) -> String {
    format!("check set: `{command}`; Hypha runs it and marks the goal met once it passes")
}

#[must_use]
pub fn met(goal: &str) -> String {
    format!("the check of {goal} passed, so it is met")
}

#[must_use]
pub fn failed(goal: &str, said: &str) -> String {
    format!("the check of {goal} failed: {said}")
}
