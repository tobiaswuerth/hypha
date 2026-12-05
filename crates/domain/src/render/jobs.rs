use crate::jobs::Yield;
use crate::profiles::Profile;
use crate::render::lists::number;
use crate::values::{Checkpoint, Node};

pub const MOST_UNFINISHED_CHARS: usize = 400;
pub const MOST_LEFT_CHARS: usize = 400;
pub const REMAINING: &str = "see what the run left in the working tree, then go on from it or start over";
pub const LOST_HOW: &str = "the run stopped before Hypha settled it: its beat lapsed, as when hypha serve ended with \
                            it, or the machine slept or crashed";
const ASKED: &str = "Answer with what should change, split the task into parts, or drop it: the task waits until this \
                     question is settled.";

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
        Yield::Silent => {
            format!("{name} never called Hypha, so the run does not count against {id}: its trace says why\n")
        }
        Yield::Returned
        | Yield::Planned
        | Yield::Unplanned
        | Yield::Reviewed
        | Yield::Unreviewed
        | Yield::Tidied
        | Yield::Untidied
        | Yield::Decided
        | Yield::Left
        | Yield::Lost => {
            format!("{name} handed {id} back\n")
        }
    }
}

#[must_use]
pub fn silent(name: &str) -> String {
    format!("{name} never called Hypha, so nothing was planned, reviewed, tidied or decided: its trace says why\n")
}

#[must_use]
pub fn planned(name: &str, added: usize, moved: usize) -> String {
    if added + moved == 0 {
        return format!("{name} added nothing to the plan\n");
    }
    format!(
        "{name} planned: {} added, {} changed\n",
        number(added, "node", "nodes"),
        number(moved, "status", "statuses")
    )
}

#[must_use]
pub fn stuck_title(id: &str, runs: usize) -> String {
    format!("{id} has no result after {runs} runs: what should change?")
}

#[must_use]
pub fn stuck(told: &[&Checkpoint]) -> String {
    format!(
        "No run finished this task. What the last runs left:\n{}{ASKED}",
        leftovers(told)
    )
}

#[must_use]
pub fn leftovers(told: &[&Checkpoint]) -> String {
    told.iter().map(|note| left(note)).collect()
}

fn left(note: &Checkpoint) -> String {
    let said = [note.uncertain.trim(), note.remaining.trim()]
        .into_iter()
        .find(|text| !text.is_empty())
        .unwrap_or("nothing");
    let kept: String = said.chars().take(MOST_LEFT_CHARS).collect();
    let cut = if kept.len() < said.len() { "…" } else { "" };
    format!("- {}: {kept}{cut}\n", note.agent)
}

#[must_use]
pub fn waits(id: &str, question: &str) -> String {
    format!("{id} now waits on {question}, which asks you what should change\n")
}

#[must_use]
pub fn reviewed(name: &str, settled: usize) -> String {
    if settled == 0 {
        return format!("{name} settled no finding\n");
    }
    format!("{name} reviewed: {} settled\n", number(settled, "finding", "findings"))
}

#[must_use]
pub fn rechecked(name: &str, id: &str, cleared: bool) -> String {
    if cleared {
        return format!("{name} cleared the mark of {id}\n");
    }
    format!("{name} left {id} marked\n")
}

#[must_use]
pub fn tidied(name: &str, retired: usize) -> String {
    if retired == 0 {
        return format!("{name} retired no node\n");
    }
    format!("{name} tidied: {} retired\n", number(retired, "node", "nodes"))
}

#[must_use]
pub fn decided(name: &str, question: &str, answered: bool) -> String {
    if answered {
        return format!(
            "{name} decided {question}
"
        );
    }
    format!(
        "{name} left {question} to the human
"
    )
}

#[must_use]
pub fn traced(file: &str) -> String {
    format!("what its command writes is kept in {file}\n")
}

#[must_use]
pub fn under_mark(node: &Node, cause: &str, shown: &str) -> String {
    let because = if cause.is_empty() {
        String::new()
    } else {
        format!(": {cause}")
    };
    format!(
        "{} \"{}\" is marked for review{because}.\nWhat it rests on changed: read the node, and what replaced its \
         source, before you decide.\n\n{}\n",
        node.id,
        node.title,
        shown.trim_end()
    )
}

#[must_use]
pub fn under_review(task: &Node) -> String {
    format!(
        "{} \"{}\" is settled, and the findings below are what it left. Each waits for a second pair of eyes.\ndone \
         when: {}\n",
        task.id, task.title, task.criterion
    )
}

#[must_use]
pub fn reclaimed(name: &str, tasks: &[String], planning: bool) -> String {
    let mut freed: Vec<String> = tasks.iter().map(|id| format!("{id} is open again")).collect();
    if planning {
        freed.push("planning is free again".to_owned());
    }
    if freed.is_empty() {
        return format!("{name}'s run stopped before it was settled");
    }
    format!("{name}'s run stopped before it was settled: {}", freed.join(", "))
}

#[must_use]
pub fn taken_back(name: &str) -> String {
    format!("{name}'s run was reclaimed before its command ended: Hypha settled it then\n")
}
