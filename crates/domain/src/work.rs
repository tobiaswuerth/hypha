use crate::answers::{Code, Failure};
use crate::fields::{MOST_TITLE_CHARS, title, worded};
use crate::kinds::Kind;
use crate::relations::SUPERSEDING;
use crate::render::delta::{freed, took_over};
use crate::render::orient::Progress;
use crate::statuses::Status;
use crate::values::{Change, Checkpoint, Claim, Node, Operation};

pub const UNNAMED_CLAIM: &str = "set HYPHA_AGENT to your agent name; the human sets HYPHA_AGENT=human to claim";
pub const NOTES: [&str; 4] = ["done", "remaining", "decisions", "uncertain"];
pub const NO_RESULT: &str = "No result: ";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ending {
    Done,
    Dropped,
    Released,
}

impl Ending {
    #[must_use]
    pub const fn status(self) -> Status {
        match self {
            Self::Done => Status::Done,
            Self::Dropped => Status::Dropped,
            Self::Released => Status::Open,
        }
    }

    #[must_use]
    pub const fn word(self) -> &'static str {
        match self {
            Self::Done => "concluded",
            Self::Dropped => "dropped",
            Self::Released => "released",
        }
    }

    #[must_use]
    pub const fn operation(self) -> Operation {
        match self {
            Self::Done | Self::Dropped => Operation::Conclude,
            Self::Released => Operation::Release,
        }
    }
}

pub fn unnamed(named: bool, session: u64) -> Result<(), Failure> {
    if named || session != 0 {
        return Ok(());
    }
    Err(refused(UNNAMED_CLAIM.to_owned()))
}

pub fn claimable(task: &Node, blockers: &[Node]) -> Result<(), Failure> {
    let id = task.id.as_str();
    if task.kind != Kind::Task {
        return Err(refused(format!(
            "{id} is a {}, not a task: only tasks are claimed; hypha next lists the ready ones",
            task.kind
        )));
    }
    if task.status.settled() {
        return Err(refused(format!(
            "{id} is {} already: hypha update {id} --status open opens it again",
            task.status
        )));
    }
    if task.status == Status::Later {
        return Err(refused(format!(
            "{id} is later: hypha update {id} --status open takes it up again"
        )));
    }
    let waiting: Vec<String> = blockers
        .iter()
        .filter(|blocker| !blocker.status.settled())
        .map(|blocker| format!("{} {} \"{}\"", blocker.id, blocker.status, blocker.title))
        .collect();
    if waiting.is_empty() {
        return Ok(());
    }
    Err(refused(format!(
        "{id} waits on {}: settle those first, or take a ready task with hypha next --claim",
        waiting.join(", ")
    )))
}

pub fn chosen(claims: &[Node]) -> Result<&Node, Failure> {
    match claims {
        [one] => Ok(one),
        [] => Err(refused(
            "you hold no claim: pass --task <id>, or claim a task with hypha next --claim".to_owned(),
        )),
        many => {
            let ids: Vec<&str> = many.iter().map(|task| task.id.as_str()).collect();
            Err(Failure::new(
                Code::Argument,
                format!("you hold {}: pass --task with one of them", ids.join(", ")),
            ))
        }
    }
}

#[must_use]
pub fn lost(task: &Node, actor: &str, history: &[Change]) -> bool {
    let holds = task.claim.as_ref().is_some_and(|claim| claim.owner == actor);
    !holds && forfeited(actor, history).is_some()
}

#[must_use]
pub fn forfeited<'a>(actor: &str, changes: &'a [Change]) -> Option<&'a str> {
    let last = changes.iter().rev().find(|change| {
        let claimed = change.operation == Operation::Claim && change.actor == actor;
        let taken = (change.operation == Operation::Claim && change.detail == took_over(actor))
            || (change.operation == Operation::Release && change.detail == freed(actor));
        claimed || taken
    })?;
    (last.actor != actor).then_some(last.entity.as_str())
}

pub fn hold(
    task: &Node,
    actor: &str,
    session: u64,
    fence: Option<i64>,
    history: &[Change],
    noted: bool,
) -> Result<(), Failure> {
    let id = task.id.as_str();
    if task.kind != Kind::Task {
        return Err(refused(format!(
            "{id} is a {}, not a task: name the task you claimed with --task",
            task.kind
        )));
    }
    let Some(claim) = task.claim.as_ref().filter(|claim| claim.owner == actor) else {
        return Err(refused(away(task, actor, history, noted)));
    };
    if let Some(given) = fence.filter(|given| *given != task.fence) {
        return Err(Failure::new(
            Code::Conflict,
            format!(
                "{id} is at fence {}, not {given}: it was claimed again since; hypha show {id} says by whom",
                task.fence
            ),
        ));
    }
    let crowded = fence.is_none() && elsewhere(claim, session);
    if crowded {
        return Err(refused(format!(
            "{id} is held by another process acting as {actor} (fence {}): if that process is gone, take it over \
             with hypha next --task {id}",
            task.fence
        )));
    }
    Ok(())
}

#[must_use]
pub const fn elsewhere(claim: &Claim, session: u64) -> bool {
    claim.session != 0 && session != 0 && claim.session != session
}

fn away(task: &Node, actor: &str, history: &[Change], noted: bool) -> String {
    let id = task.id.as_str();
    let state = match &task.claim {
        Some(claim) => format!("{} holds it with fence {}", claim.owner, task.fence),
        None => format!("it is {}", task.status),
    };
    let concluded = history
        .iter()
        .rev()
        .find(|change| change.operation == Operation::Conclude)
        .is_some_and(|change| change.actor == actor);
    if concluded && task.status.settled() {
        return format!(
            "{id} is {} already, concluded by you: nothing to do; hypha show {id} lists its findings",
            task.status
        );
    }
    if !lost(task, actor, history) {
        return format!("{id} is not claimed by you: {state}; claim a ready task with hypha next --claim");
    }
    let kept = if noted {
        "your checkpoint is kept as a late one; "
    } else {
        ""
    };
    format!("{id} is no longer yours: {state}; {kept}keep your findings with hypha add finding \"<title>\" --from {id}")
}

#[must_use]
pub fn noted(notes: &[&str]) -> bool {
    notes.iter().any(|note| !note.trim().is_empty())
}

pub fn ending(drop: bool, release: bool) -> Result<Ending, Failure> {
    match (drop, release) {
        (true, true) => Err(Failure::new(
            Code::Argument,
            "--drop and --release exclude each other: drop ends the task, release hands it back open",
        )),
        (true, false) => Ok(Ending::Dropped),
        (false, true) => Ok(Ending::Released),
        (false, false) => Ok(Ending::Done),
    }
}

pub fn grounded(task: &Node, ending: Ending, findings: usize, nothing: bool) -> Result<(), Failure> {
    if nothing && findings > 0 {
        return Err(Failure::new(
            Code::Argument,
            "--nothing says there is no finding: leave it out, or leave out --finding and --findings",
        ));
    }
    if ending == Ending::Released || nothing || findings > 0 {
        return Ok(());
    }
    Err(refused(format!(
        "concluding {} needs a finding, also when it did not work: pass --finding \"<what you found>\", --findings \
         <id>, or --nothing \"<why there is none>\"",
        task.id
    )))
}

pub fn citable(node: &Node) -> Result<(), Failure> {
    if SUPERSEDING.contains(&node.kind) && node.status.current() {
        return Ok(());
    }
    Err(refused(format!(
        "{} is no current finding, decision or summary ({} {}): name a stated or verified finding, an active \
         decision or a current summary, or add a finding with --finding",
        node.id, node.status, node.kind
    )))
}

pub fn stated(kind: Kind, title: String) -> Result<String, Failure> {
    if kind != Kind::Finding || !title.starts_with(NO_RESULT) {
        return Ok(title);
    }
    Err(Failure::new(
        Code::Argument,
        format!(
            "a finding that starts with \"{}\" is what conclude --nothing records: say what you found, or conclude \
             with --nothing \"<reason>\"",
            NO_RESULT.trim_end()
        ),
    ))
}

pub fn finding_title(text: &str) -> Result<String, Failure> {
    if !worded(text) {
        return Err(Failure::new(
            Code::Argument,
            "a finding given with --finding needs a word: say in one line what the task found",
        ));
    }
    let kept = title(text).map_err(|_| {
        Failure::new(
            Code::Argument,
            format!(
                "a finding given with --finding is one line of 1 to {MOST_TITLE_CHARS} characters: shorten it, or \
                 add it with hypha add finding \"<title>\" --body \"<details>\" and pass --findings <id>"
            ),
        )
    })?;
    stated(Kind::Finding, kept)
}

pub fn no_result_title(reason: &str) -> Result<String, Failure> {
    if !worded(reason) {
        return Err(Failure::new(
            Code::Argument,
            "--nothing needs a reason: say in one line why the task gave no result",
        ));
    }
    let most = MOST_TITLE_CHARS.saturating_sub(NO_RESULT.chars().count());
    title(&format!("{NO_RESULT}{}", reason.trim())).map_err(|_| {
        Failure::new(
            Code::Argument,
            format!(
                "the reason for --nothing is one line of at most {most} characters: shorten it and put the rest in \
                 --done"
            ),
        )
    })
}

#[must_use]
pub fn last_checkpoint(checkpoints: &[Checkpoint]) -> Option<&Checkpoint> {
    checkpoints
        .iter()
        .filter(|checkpoint| !checkpoint.late)
        .max_by_key(|checkpoint| checkpoint.seq)
}

#[must_use]
pub fn claimed_since(history: &[Change]) -> i64 {
    history
        .iter()
        .filter(|change| change.operation == Operation::Claim)
        .map(|change| change.seq)
        .max()
        .unwrap_or_default()
}

pub fn resumable(task: &Node, checkpoints: &[Checkpoint], history: &[Change], parts: &[Node]) -> Result<(), Failure> {
    let claimed = claimed_since(history);
    let noted = last_checkpoint(checkpoints).is_some_and(|checkpoint| checkpoint.seq > claimed);
    let split = parts.iter().any(|part| part.created_seq > claimed);
    if noted || split {
        return Ok(());
    }
    let id = task.id.as_str();
    Err(refused(format!(
        "releasing {id} needs a checkpoint since it was claimed, or parts added to it: pass --done, --remaining, \
         --decisions or --uncertain, or split it with hypha add task \"<part>\" --parent {id} --criterion \"<how to \
         tell>\", so that the next agent can go on"
    )))
}

pub fn whole(task: &Node, parts: &[Node]) -> Result<(), Failure> {
    let open: Vec<String> = parts
        .iter()
        .filter(|part| part.kind == Kind::Task && !part.status.settled())
        .map(|part| format!("{} {} \"{}\"", part.id, part.status, part.title))
        .collect();
    if open.is_empty() {
        return Ok(());
    }
    let id = task.id.as_str();
    Err(refused(format!(
        "{id} has open parts {}: settle them first, or hand {id} back with hypha conclude --release",
        open.join(", ")
    )))
}

#[must_use]
pub fn complete(progress: &Progress) -> bool {
    let tasks = &progress.tasks;
    !tasks.is_empty() && tasks.iter().all(|task| task.status.settled())
}

#[must_use]
pub fn unplanned(progress: &Progress) -> bool {
    progress
        .tasks
        .iter()
        .all(|task| task.status.settled() || task.status == Status::Later)
}

fn refused(message: String) -> Failure {
    Failure::new(Code::Refused, message)
}
