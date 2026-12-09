use crate::ago::lease;
use crate::planning::Turn;
use crate::proofs::Proof;
use crate::render::jobs::leftover;
use crate::render::lists::{DOT, brief, cut, more, number, section};
use crate::render::orient::Progress;
use crate::render::proofs::told;
use crate::values::{Checkpoint, Node};
use crate::waiting::Deadlock;
use crate::work::complete;

pub const MOST_PLANNED: usize = 5;
pub const MOST_KNOWN_CHARS: usize = 600;
pub const MOST_LEFT_CHARS: usize = 200;
pub const NEW_GOAL: &str = "hypha add goal \"<what success means>\" --criterion \"<how to tell>\"";
pub const ASK_FOR_GOAL: &str =
    "only the human sets goals: ask for one with hypha add question \"<what you need>\" --to human, or end here";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Left {
    pub task: Node,
    pub note: Option<Checkpoint>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Stuck {
    pub task: Node,
    pub runs: usize,
    pub left: Vec<Checkpoint>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Answered {
    pub question: Node,
    pub answer: Node,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Blocked {
    pub task: Node,
    pub blockers: Vec<Node>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Waiting {
    pub task: Node,
    pub waiting: Vec<Node>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Later {
    pub item: Node,
    pub serves: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Agenda {
    pub goals: Vec<Progress>,
    pub closed: usize,
    pub waiting: Vec<Waiting>,
    pub turn: Turn,
    pub claim: bool,
    pub questions: Vec<Node>,
    pub hypotheses: Vec<Node>,
    pub blocked: Vec<Blocked>,
    pub claims: Vec<Node>,
    pub deadlocks: Vec<Deadlock>,
    pub unfinished: Vec<Left>,
    pub stuck: Vec<Stuck>,
    pub unmet: Vec<Progress>,
    pub answered: Vec<Answered>,
    pub later: Vec<Later>,
    pub proofs: Vec<Proof>,
    pub ready: usize,
    pub minutes: u32,
    pub tasks: usize,
    pub human: bool,
    pub now: i64,
}

#[must_use]
pub fn how(minutes: u32, tasks: usize) -> String {
    format!(
        "each task is as much as one worker carries through in {minutes} min: work that builds on what it finds stays \
         in one task, so that one agent keeps what it learned, and a small goal takes one task. Name the files, \
         commands or addresses it needs; its criterion is one thing anyone can see. Add at most {tasks} now, the ones \
         that can start; later rounds add more from their results. Split an unfinished task into parts with --parent \
         <task>, or drop it with hypha update <task> --status dropped"
    )
}

#[must_use]
pub fn agenda(agenda: &Agenda) -> String {
    if agenda.goals.is_empty() && !agenda.later.is_empty() {
        let head = format!(
            "nothing ready: no goal is open; take a later one up with hypha update <id> --status open, or {}\n",
            next_goal(agenda.human, " sets the next")
        );
        return head + &parking(&agenda.later);
    }
    if agenda.goals.is_empty() && agenda.closed == 0 {
        return format!("nothing ready, and no goal yet: {}\n", next_goal(agenda.human, ""));
    }
    if agenda.goals.is_empty() {
        return format!(
            "nothing ready: every goal is met or dropped; {}\n",
            next_goal(agenda.human, " sets the next")
        );
    }
    let settled: Vec<String> = agenda
        .goals
        .iter()
        .filter(|progress| complete(progress))
        .map(|progress| closing(&progress.goal, &agenda.proofs, agenda.now))
        .collect();
    let waiting: Vec<String> = agenda
        .waiting
        .iter()
        .map(|waiting| waited(waiting, agenda.now))
        .collect();
    let mut lines = vec![head(agenda)];
    lines.extend(cut(&settled, MOST_PLANNED, "hypha find --kind goal --status open"));
    lines.extend(cut(&waiting, MOST_PLANNED, "hypha find --status claimed"));
    let mut text = lines.join("\n") + "\n";
    if agenda.claim && matches!(agenda.turn, Turn::Plan(_)) {
        text.push_str(&plan(agenda));
    }
    text
}

fn closing(goal: &Node, proofs: &[Proof], now: i64) -> String {
    let settled = format!("{} \"{}\" has all its tasks settled", goal.id, goal.title);
    match proofs.iter().find(|proof| proof.goal == goal.id) {
        Some(proof) => format!(
            "{settled}: Hypha marks it met once its check passes; {}",
            told(proof, now)
        ),
        None => format!(
            "{settled}: check its criterion, then hypha update {} --status met",
            goal.id
        ),
    }
}

fn next_goal(human: bool, then: &str) -> String {
    if human {
        return format!("{NEW_GOAL}{then}");
    }
    ASK_FOR_GOAL.to_owned()
}

#[must_use]
pub fn resting(owner: &str, human: bool) -> String {
    let starts = if human {
        "hypha hint \"<what to plan>\", or hypha add goal or question, starts the next one"
    } else {
        "only the human starts the next one, with a goal, a hint or an answer; ask with hypha add question \"<what you \
         need>\" --to human, or end here"
    };
    format!("none, and nothing new since {owner}'s planning round: {starts}")
}

#[must_use]
pub fn waits(blocked: &Blocked) -> String {
    let ids: Vec<&str> = blocked.blockers.iter().map(|blocker| blocker.id.as_str()).collect();
    let task = &blocked.task;
    format!("{} \"{}\" waits on {}", task.id, task.title, ids.join(", "))
}

#[must_use]
pub fn holder(task: &Node, now: i64) -> String {
    let (owner, until) = task
        .claim
        .as_ref()
        .map_or(("", 0), |claim| (claim.owner.as_str(), claim.lease_until));
    format!("{owner} on {} \"{}\"{DOT}{}", task.id, task.title, lease(until, now))
}

fn head(agenda: &Agenda) -> String {
    match (&agenda.turn, agenda.claim) {
        (Turn::Plan(held), true) if agenda.ready > 0 => format!(
            "a goal has no open task yet: you plan it first, the planning lease is yours ({}), and {} wait",
            lease(held.until, agenda.now),
            number(agenda.ready, "ready task", "ready tasks")
        ),
        (Turn::Plan(held), true) => format!(
            "nothing ready: you plan what comes next, the planning lease is yours ({})",
            lease(held.until, agenda.now)
        ),
        (Turn::Plan(_), false) => {
            "nothing ready: hypha next --claim takes the planning lease and lists what to plan".to_owned()
        }
        (Turn::Busy(held), _) => format!(
            "nothing ready: {} plans what comes next ({}); meanwhile hypha review",
            held.owner,
            lease(held.until, agenda.now)
        ),
        (Turn::Idle(held), _) => format!(
            "nothing ready, and nothing new since the last planning round by {}: hypha review, or wait for new \
             goals, questions, findings or hints",
            held.owner
        ),
    }
}

fn waited(waiting: &Waiting, now: i64) -> String {
    let ids: Vec<&str> = waiting.waiting.iter().map(|task| task.id.as_str()).collect();
    let verb = if ids.len() == 1 { "waits" } else { "wait" };
    format!("{}: {} {verb} on it", holder(&waiting.task, now), ids.join(", "))
}

fn plan(agenda: &Agenda) -> String {
    let goals: Vec<Vec<String>> = agenda
        .goals
        .iter()
        .map(|progress| aim(progress, &agenda.proofs, agenda.now))
        .collect();
    let unfinished: Vec<Vec<String>> = agenda.unfinished.iter().map(|each| vec![left(each)]).collect();
    let answered: Vec<Vec<String>> = agenda.answered.iter().map(|each| vec![replied(each)]).collect();
    let stuck: Vec<Vec<String>> = agenda.stuck.iter().map(|each| vec![stalled(each)]).collect();
    let unmet: Vec<Vec<String>> = agenda.unmet.iter().map(|each| vec![unreached(each)]).collect();
    let questions: Vec<Vec<String>> = agenda.questions.iter().map(|node| vec![asked(node)]).collect();
    let hypotheses: Vec<Vec<String>> = agenda.hypotheses.iter().map(|node| vec![titled(node)]).collect();
    let blocked: Vec<Vec<String>> = agenda.blocked.iter().map(|each| vec![waits(each)]).collect();
    let claims: Vec<Vec<String>> = agenda
        .claims
        .iter()
        .map(|task| vec![holder(task, agenda.now)])
        .collect();
    let deadlocks: Vec<Vec<String>> = agenda
        .deadlocks
        .iter()
        .map(|each| {
            vec![format!(
                "{} wait on each other: {}",
                each.members.join(", "),
                each.command()
            )]
        })
        .collect();
    let lists = [
        (
            "DEADLOCK",
            deadlocks,
            "break these first, and the next round lists the rest",
        ),
        ("GOALS", goals, "hypha find --kind goal --status open"),
        ("UNMET", unmet, "hypha find --kind goal --status open"),
        ("ANSWERED", answered, "hypha find --kind question --status answered"),
        ("UNFINISHED", unfinished, "hypha find --kind task --status open"),
        ("STUCK", stuck, "hypha find --kind task --status open"),
        ("QUESTIONS", questions, "hypha find --kind question --status open"),
        ("UNTESTED", hypotheses, "hypha find --kind hypothesis --status open"),
        ("BLOCKED", blocked, "hypha find --kind task --status open"),
        ("CLAIMS", claims, "hypha find --status claimed"),
    ];
    let mut text = String::new();
    for (label, entries, call) in lists {
        text.push_str(&listed(label, entries, call));
    }
    text.push_str(&parking(&agenda.later));
    let parent = agenda
        .goals
        .first()
        .map_or("<goal>", |progress| progress.goal.id.as_str());
    let add = format!(
        "hypha add task \"<title>\" --parent {parent} --from <the findings and tasks it follows from, or {parent}> \
         --criterion \"<how to tell>\""
    );
    text + &section("ADD", &[add]) + &section("HOW", &[how(agenda.minutes, agenda.tasks)])
}

fn listed(label: &str, entries: Vec<Vec<String>>, call: &str) -> String {
    if entries.is_empty() {
        return String::new();
    }
    let hidden = entries.len().saturating_sub(MOST_PLANNED);
    let mut lines: Vec<String> = entries.into_iter().take(MOST_PLANNED).flatten().collect();
    lines.extend((hidden > 0).then(|| more(hidden, call)));
    section(label, &lines)
}

fn parking(waiting: &[Later]) -> String {
    let entries = waiting.iter().map(|each| vec![parked(each)]).collect();
    listed("LATER", entries, "hypha find --status later")
}

fn parked(parked: &Later) -> String {
    let item = &parked.item;
    let mut parts = vec![titled(item)];
    if !parked.serves.is_empty() {
        parts.push(format!("serves {}", parked.serves.join(", ")));
    }
    parts.push(format!("hypha update {} --status open", item.id));
    parts.join(DOT)
}

fn left(left: &Left) -> String {
    let task = &left.task;
    let mut parts = vec![format!("{} \"{}\"", task.id, task.title)];
    if let Some(note) = &left.note {
        parts.extend(
            [note.remaining.as_str(), note.uncertain.as_str()]
                .iter()
                .map(|said| one_line(said, MOST_LEFT_CHARS))
                .filter(|said| !said.is_empty()),
        );
    }
    parts.join(DOT)
}

fn replied(answered: &Answered) -> String {
    let (question, answer) = (&answered.question, &answered.answer);
    let mut parts = vec![
        titled(question),
        format!("answered by {}", answer.author),
        format!("{} \"{}\"", answer.id, answer.title),
    ];
    let said = one_line(&answer.body, MOST_LEFT_CHARS);
    parts.extend((!said.is_empty()).then_some(said));
    parts.join(DOT)
}

fn stalled(stuck: &Stuck) -> String {
    let task = &stuck.task;
    let mut parts = vec![
        format!("{} \"{}\"", task.id, task.title),
        format!("{} runs without a result", stuck.runs),
    ];
    parts.extend(stuck.left.iter().map(leftover));
    parts.join(DOT)
}

fn one_line(text: &str, most: usize) -> String {
    let flat = text.split_whitespace().collect::<Vec<&str>>().join(" ");
    if flat.chars().count() <= most {
        return flat;
    }
    let kept: String = flat.chars().take(most).collect();
    format!("{}…", kept.trim_end())
}

fn aim(progress: &Progress, proofs: &[Proof], now: i64) -> Vec<String> {
    let mut lines = vec![goal_line(progress)];
    let known = one_line(&progress.goal.body, MOST_KNOWN_CHARS);
    if !known.is_empty() {
        lines.push(format!("known: {known}"));
    }
    lines.extend(
        proofs
            .iter()
            .filter(|proof| proof.goal == progress.goal.id)
            .map(|proof| told(proof, now)),
    );
    lines
}

fn goal_line(progress: &Progress) -> String {
    let goal = &progress.goal;
    let mut parts = vec![format!("{} \"{}\"", goal.id, goal.title)];
    if !goal.criterion.is_empty() {
        parts.push(format!(
            "when: {}",
            brief(&goal.criterion, &format!("hypha show {}", goal.id))
        ));
    }
    if progress.tasks.is_empty() {
        parts.push("no tasks yet".to_owned());
    } else {
        let settled = progress.tasks.iter().filter(|task| task.status.settled()).count();
        parts.push(format!("{settled} of {} tasks settled", progress.tasks.len()));
    }
    parts.join(DOT)
}

fn unreached(progress: &Progress) -> String {
    let goal = &progress.goal;
    format!(
        "{} \"{}\"{DOT}all {} tasks settled and not met: the last planning round left it as it was",
        goal.id,
        goal.title,
        progress.tasks.len()
    )
}

fn asked(question: &Node) -> String {
    let to = if question.recipient.is_empty() {
        String::new()
    } else {
        format!(" to {}", question.recipient)
    };
    format!(
        "{} \"{}\" asked by {}{to}",
        question.id, question.title, question.author
    )
}

fn titled(node: &Node) -> String {
    format!("{} \"{}\"", node.id, node.title)
}
