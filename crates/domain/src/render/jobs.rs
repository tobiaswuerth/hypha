use crate::jobs::Yield;
use crate::profiles::Profile;
use crate::render::lists::number;
use crate::values::Node;

pub const MOST_UNFINISHED_CHARS: usize = 400;
pub const REMAINING: &str = "see what the run left in the working tree, then go on from it or start over";
pub const STUCK: &str = "Each run ended before it concluded, and the checkpoints of the task say how. Answer with what \
                         should change, split the task into parts, or drop it: the task waits until this question is \
                         settled.";

#[must_use]
pub fn idle(name: &str, agenda: &str) -> String {
    format!("nothing for {name} to do\n{agenda}")
}

#[must_use]
pub fn assigned(name: &str, profile: &Profile, task: Option<&Node>) -> String {
    match task {
        Some(task) => format!("{name} {} {} \"{}\"\n", profile.doing, task.id, task.title),
        None => format!("{name} {}\n", profile.doing),
    }
}

#[must_use]
pub fn unfinished(how: &str) -> String {
    format!("the run ended before it concluded: {}", how.trim())
        .chars()
        .take(MOST_UNFINISHED_CHARS)
        .collect()
}

#[must_use]
pub fn settled(name: &str, id: &str, yielded: Yield) -> String {
    match yielded {
        Yield::Concluded => format!("{name} concluded {id}\n"),
        Yield::Dropped => format!("{name} dropped {id}\n"),
        Yield::Nothing => format!("{name} left {id} without a result: it is handed back with a checkpoint\n"),
        Yield::Returned | Yield::Planned | Yield::Unplanned => format!("{name} handed {id} back\n"),
    }
}

#[must_use]
pub fn planned(name: &str, added: usize) -> String {
    if added == 0 {
        return format!("{name} added nothing to the plan\n");
    }
    format!("{name} planned: {} added\n", number(added, "node", "nodes"))
}

#[must_use]
pub fn stuck_title(id: &str, runs: usize) -> String {
    format!("{id} has no result after {runs} runs: what should change?")
}

#[must_use]
pub fn waits(id: &str, question: &str) -> String {
    format!("{id} now waits on {question}, which asks you what should change\n")
}
