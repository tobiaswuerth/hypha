use crate::profiles::Profile;
use crate::render::lists::number;
use crate::statuses::Status;
use crate::values::Node;

pub const MOST_UNFINISHED_CHARS: usize = 400;
pub const REMAINING: &str = "see what the run left in the working tree, then go on from it or start over";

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
pub fn settled(name: &str, task: &Node) -> String {
    let id = task.id.as_str();
    match task.status {
        Status::Done => format!("{name} concluded {id}\n"),
        Status::Dropped => format!("{name} dropped {id}\n"),
        _ => format!("{name} handed {id} back\n"),
    }
}

#[must_use]
pub fn left(name: &str, id: &str) -> String {
    format!("{name} left {id} without a result: it is handed back with a checkpoint\n")
}

#[must_use]
pub fn planned(name: &str, added: usize) -> String {
    if added == 0 {
        return format!("{name} added nothing to the plan\n");
    }
    format!("{name} planned: {} added\n", number(added, "node", "nodes"))
}
