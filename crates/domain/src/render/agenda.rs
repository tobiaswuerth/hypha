use crate::ago::lease;
use crate::planning::Turn;
use crate::render::lists::{DOT, brief, cut, number, section};
use crate::render::orient::Progress;
use crate::values::Node;
use crate::work::complete;

pub const MOST_PLANNED: usize = 5;
pub const NEW_GOAL: &str = "hypha add goal \"<what success means>\" --criterion \"<how to tell>\"";
pub const HOW: &str = "a few broad steps for each goal, each with a criterion; whoever claims one and finds it too big \
                       splits it into parts with --parent";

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
    pub ready: usize,
    pub now: i64,
}

#[must_use]
pub fn agenda(agenda: &Agenda) -> String {
    if agenda.goals.is_empty() && agenda.closed == 0 {
        return format!("nothing ready, and no goal yet: {NEW_GOAL}\n");
    }
    if agenda.goals.is_empty() {
        return format!("nothing ready: every goal is met or dropped; {NEW_GOAL} sets the next\n");
    }
    let settled: Vec<String> = agenda
        .goals
        .iter()
        .filter(|progress| complete(progress))
        .map(|progress| {
            let goal = &progress.goal;
            format!(
                "{} \"{}\" has all its tasks settled: check its criterion, then hypha update {} --status met",
                goal.id, goal.title, goal.id
            )
        })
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

#[must_use]
pub fn resting(owner: &str) -> String {
    format!(
        "none, and nothing new since {owner}'s planning round: hypha hint \"<what to plan>\", or hypha add goal or \
         question, starts the next one"
    )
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
    let goals: Vec<String> = agenda.goals.iter().map(aim).collect();
    let questions: Vec<String> = agenda.questions.iter().map(titled).collect();
    let hypotheses: Vec<String> = agenda.hypotheses.iter().map(titled).collect();
    let blocked: Vec<String> = agenda.blocked.iter().map(waits).collect();
    let claims: Vec<String> = agenda.claims.iter().map(|task| holder(task, agenda.now)).collect();
    let lists = [
        ("GOALS", goals, "hypha find --kind goal --status open"),
        ("QUESTIONS", questions, "hypha find --kind question --status open"),
        ("UNTESTED", hypotheses, "hypha find --kind hypothesis --status open"),
        ("BLOCKED", blocked, "hypha find --kind task --status open"),
        ("CLAIMS", claims, "hypha find --status claimed"),
    ];
    let mut text = String::new();
    for (label, lines, call) in lists {
        if !lines.is_empty() {
            text.push_str(&section(label, &cut(&lines, MOST_PLANNED, call)));
        }
    }
    let parent = agenda
        .goals
        .first()
        .map_or("<goal>", |progress| progress.goal.id.as_str());
    let add = format!("hypha add task \"<title>\" --parent {parent} --criterion \"<how to tell>\"");
    text + &section("ADD", &[add]) + &section("HOW", &[HOW.to_owned()])
}

fn aim(progress: &Progress) -> String {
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

fn titled(node: &Node) -> String {
    format!("{} \"{}\"", node.id, node.title)
}
