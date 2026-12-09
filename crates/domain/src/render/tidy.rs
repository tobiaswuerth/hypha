use crate::render::line::line;
use crate::render::lists::{DOT, more, number};
use crate::tidy::{Behind, Marked, Mess, Project};
use crate::values::Node;

pub const MOST_LISTED: usize = 10;
const REST: &str = "the next tidy run lists them";
const DUPLICATES: &str = "DUPLICATES  findings of one area that say the same: merge each set into one finding";
const MOOT: &str = "MOOT TASKS  open tasks of a goal that is met or dropped";
const LOOSE: &str = "LOOSE  goals and tasks an agent added outside every goal of the human: put each under the goal it \
                     serves";
const CONTRADICTED: &str = "CONTRADICTED  current nodes that current nodes both support and oppose";
const BEHIND: &str = "BEHIND  areas that gained nodes since their summary: write a new summary that covers them";
const MARKED: &str = "MARKED  nodes that rest on something that changed: read what it rests on, then settle the mark";

const PROJECT: &str = "PROJECT  write the summary of the whole project, as the PROJECT rule says; the other items wait \
                       for the next tidy run";

#[must_use]
pub fn matter(mess: &Mess) -> String {
    if let Some(project) = &mess.project {
        return projected(project);
    }
    let sets: Vec<String> = mess
        .duplicates
        .iter()
        .enumerate()
        .map(|(index, set)| set_text(index + 1, set))
        .collect();
    let moot: Vec<String> = mess.moot.iter().map(|node| row(node, false)).collect();
    let loose: Vec<String> = mess.loose.iter().map(|node| row(node, false)).collect();
    let contradicted: Vec<String> = mess.contradicted.iter().map(|node| row(node, false)).collect();
    let marked: Vec<String> = mess.marked.iter().map(carried).collect();
    let behind: Vec<String> = mess.behind.iter().map(lagging).collect();
    let mut parts = vec![format!("{} to tidy\n", number(mess.items(), "item", "items"))];
    for (label, rows) in [
        (DUPLICATES, sets),
        (MOOT, moot),
        (LOOSE, loose),
        (CONTRADICTED, contradicted),
        (MARKED, marked),
        (BEHIND, behind),
    ] {
        if !rows.is_empty() {
            parts.push(listed(label, rows));
        }
    }
    parts.join("\n")
}

fn projected(project: &Project) -> String {
    let since = if project.previous.is_some() {
        "the last one"
    } else {
        "the start"
    };
    let head = format!(
        "the summary of the whole project is due: {} since {since}\n",
        number(project.runs, "run", "runs")
    );
    let mut rows = vec![PROJECT.to_owned()];
    if let Some(previous) = &project.previous {
        rows.push(format!("- the one before: {}", line(previous, &[])));
        rows.extend(previous.body.lines().map(|said| format!("  {said}")));
    }
    let goals: Vec<String> = project.goals.iter().map(|goal| row(goal, false)).collect();
    let hidden = goals.len().saturating_sub(MOST_LISTED);
    rows.extend(goals.into_iter().take(MOST_LISTED));
    if hidden > 0 {
        rows.push(format!("- {}", more(hidden, "hypha find --kind goal")));
    }
    format!("{head}\n{}\n", rows.join("\n"))
}

fn listed(label: &str, rows: Vec<String>) -> String {
    let hidden = rows.len().saturating_sub(MOST_LISTED);
    let mut shown: Vec<String> = rows.into_iter().take(MOST_LISTED).collect();
    if hidden > 0 {
        shown.push(format!("- {}", more(hidden, REST)));
    }
    format!("{label}\n{}\n", shown.join("\n"))
}

fn set_text(number: usize, set: &[Node]) -> String {
    let rows: Vec<String> = set.iter().map(|node| row(node, true)).collect();
    format!("set {number}\n{}", rows.join("\n"))
}

fn lagging(behind: &Behind) -> String {
    let (area, newer) = (&behind.area, behind.newer);
    match &behind.summary {
        Some(summary) => format!(
            "- {area}{DOT}{newer} nodes newer than {} \"{}\"",
            summary.id, summary.title
        ),
        None => format!("- {area}{DOT}{newer} nodes and no summary"),
    }
}

fn carried(marked: &Marked) -> String {
    let said = line(&marked.node, &[]);
    if marked.cause.is_empty() {
        return format!("- {said}");
    }
    format!("- {said}{DOT}{}", marked.cause)
}

fn row(node: &Node, refs: bool) -> String {
    let said = line(node, &[]);
    if refs && !node.refs.is_empty() {
        return format!("- {said}{DOT}refs {}", node.refs.join(", "));
    }
    format!("- {said}")
}
