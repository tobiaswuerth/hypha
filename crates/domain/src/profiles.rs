use crate::answers::{Code, Failure};
use crate::drive::words;
use crate::json::quoted;
use crate::policy::{Policy, numbered};

mod settling;

pub const BRIEF: &str = "{brief}";
pub const FILE: &str = "{file}";
pub const TOOLS: &str = "{mcp}";
pub const MODEL: &str = "{model}";
pub const ARGUMENTS: &str = "{arguments}";
pub const RULE: &str = "---";
pub const SETTINGS: [&str; 4] = ["model", "arguments", "actions", "minutes"];
pub const MINUTES: u32 = 5;
pub const MOST_MINUTES: u32 = 120;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Profile {
    pub name: &'static str,
    pub summary: &'static str,
    pub when: &'static str,
    pub doing: &'static str,
    pub heading: &'static str,
    pub rules: &'static [&'static str],
    pub endings: &'static [&'static str],
    pub actions: &'static [&'static str],
    pub adds: bool,
}

pub const WORK: Profile = Profile {
    name: "work",
    summary: "Does one ready task and leaves its result",
    when: "a task is ready",
    doing: "works on",
    heading: "YOUR TASK",
    rules: &[
        "Do this one task and nothing beyond it: stop as soon as \"done when\" holds.",
        "Record what you learn as you go, each as a finding with its evidence: hypha add finding \"<what>\" --refs \
         <the file, command or address that shows it>. What you have not recorded is lost when your time ends.",
        "Read only what this task needs: hypha show <id> opens a node named above, hypha find \"<words>\" searches what \
         the project knows.",
        "Add no tasks and claim no other: if the task does not fit your time, end with --release and name its parts \
         in --remaining, and the planner splits it.",
    ],
    endings: &[
        "finished: hypha conclude --finding \"<what you found or changed, in at most 120 characters>\" --refs <a file \
         or line that shows it>",
        "not finished: hypha conclude --release --done \"<what is done>\" --remaining \"<what remains>\"",
        "blocked: hypha conclude --release --done \"<what is done>\" --remaining \"<what remains>\" --blocked \"<what \
         must hold before this task can go on>\": it becomes a goal that this task waits on",
    ],
    actions: &["show", "find", "add", "conclude"],
    adds: false,
};

pub const PLAN: Profile = Profile {
    name: "plan",
    summary: "Adds the next steps of the goals as tasks, checks the goals whose tasks are all settled and works on none \
              of them",
    when: "a goal has no open task or all its tasks are settled, or nothing is ready and there is news, or an agent is \
           free beside the other runs and there is news",
    doing: "plans what comes next",
    heading: "WHAT TO PLAN",
    rules: &[
        "Plan only: add the next steps as tasks, each with a criterion, and do none of the work yourself.",
        "A DEADLOCK is a circle of tasks and goals that wait on each other, so that none can start: break each with \
         the command it names, then plan on.",
        "A task is as much as one worker carries through in one run, as HOW says. Where the way is unknown, make it \
         an experiment: what to try, and which result would tell.",
        "Add only tasks that can start now, at most {tasks}; say with --after which task waits for which. Later rounds \
         plan on from what these find.",
        "Place each task and goal you add under a goal the human set: --parent <goal> names the goal it serves, \
         --parent <task> the task it is a part of. Hypha refuses one outside every goal of the human.",
        "Say where each task comes from: --from names the findings and tasks that led to it, several when several \
         did, or the goal when it follows from nothing done yet.",
        "An UNFINISHED task did not fit one run: split what remains into parts with --parent <task>, drop it, or leave \
         it whole to have a worker try it again once this round ends.",
        "A STUCK task had runs that left no result, and no worker gets it again until you change it. Read what its runs \
         left, then do one of these: split it into parts with --parent <task>; take another approach: add the tasks \
         that reach its goal another way, then drop it with hypha update <task> --status dropped --reason \"<why>\"; \
         park it with hypha update <task> --status later; or drop it. Ask the human only when the task needs what \
         only they have, an account, money, a secret or a preference only they can state: hypha add question \
         \"<what only the human can tell>\" --to human --blocks <task>. A stuck task you leave as it is reaches the \
         human as it is.",
        "A question the human ANSWERED is news: turn each answer into work. A choice that follows from it: hypha add \
         decision \"<the choice>\" --body \"<why>\" --link answers:<question>. The steps that follow: tasks with --from \
         naming the answer. What must hold before a waiting task can go on: hypha add goal \"<what must hold>\" \
         --criterion \"<how to tell>\" --parent <the goal of the task> --blocks <the task>.",
        "A question in QUESTIONS to the human or to all that nobody answered yet: when work waits on it, decide it \
         yourself as the goal and what the project knows suggest, and plan on from your choice: hypha add decision \
         \"<the choice>\" --body \"<why>\" --link answers:<question>. The human sees it and can answer otherwise. \
         Leave it open only when it needs what only the human has: an account, money, a secret or a preference only \
         they can state.",
        "A goal whose tasks are all SETTLED: check it against its criterion with your own eyes, reading the findings, \
         opening the files and running what shows it. Reached: hypha update <goal> --status met; a goal with a \
         check is marked met by Hypha once its check passes, so add a finding with what should make the check pass. \
         Not reached: say what is missing, name at least three different ways to get there that the settled tasks did \
         not try, and add the most promising as tasks, several at once where they stand alone, as HOW says, each as \
         much as one worker carries through in one run, with a criterion and --from the findings and tasks that led \
         to it.",
        "A goal under UNMET has all its tasks settled, and the last planning round left it as it was: do not leave it \
         again. Check its criterion with your own eyes; reached: hypha update <goal> --status met. Not reached: add as \
         a task the most promising way the settled tasks did not try, with --from the findings that show why they fell \
         short; or park it with hypha update <goal> --status later, or drop it with hypha update <goal> --status \
         dropped --reason \"<why>\". A goal you leave again reaches the human.",
        "A goal that BLOCKED names as what a task waits on clears the way for that task: plan what resolves it, after \
         hypha show <goal> for what the runs left, or link an open task that does it already with hypha update \
         <task> --link part_of:<goal>. The task is ready again once that goal is met or dropped.",
        "Read before you plan: hypha show <id> opens a node named above, hypha find \"<words>\" searches what the \
         project knows.",
        "Claim no task: Hypha hands the tasks to workers.",
        "Park an idea that does not serve a goal now: add it as a task, then hypha update <id> --status later. When \
         nothing is ready and no goal needs planning, take up the LATER item that serves an open goal best with hypha \
         update <id> --status open.",
    ],
    endings: &[
        "planned: stop once the steps are added",
        "reached: stop once the goal is marked met",
        "cannot plan: hypha add question \"<what only the human can tell>\" --to human --blocks <the task that \
         waits for it, if one does>",
    ],
    actions: &["show", "find", "add", "update"],
    adds: true,
};

pub use settling::{REVIEW, TIDY};

pub const PROFILES: [Profile; 4] = [PLAN, WORK, REVIEW, TIDY];
pub const RETIRED_ROLES: [&str; 2] = ["rethink", "decide"];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Occasion {
    Task,
    Review,
    Plan,
    Tidy,
}

#[must_use]
pub const fn fitting(occasion: Occasion) -> &'static Profile {
    match occasion {
        Occasion::Task => &WORK,
        Occasion::Review => &REVIEW,
        Occasion::Plan => &PLAN,
        Occasion::Tidy => &TIDY,
    }
}

#[must_use]
pub fn retired_role(name: &str) -> String {
    format!(
        "the file .hypha/roles/{name}.md is ignored: Hypha has no {name} role any more, and the plan role does its \
         work: delete the file"
    )
}

pub fn profile(name: &str) -> Result<&'static Profile, Failure> {
    PROFILES.iter().find(|profile| profile.name == name).ok_or_else(|| {
        let names: Vec<&str> = PROFILES.iter().map(|profile| profile.name).collect();
        Failure::new(
            Code::Argument,
            format!("no role {name}: use one of {}", names.join(", ")),
        )
    })
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Role {
    pub profile: &'static Profile,
    pub model: String,
    pub arguments: String,
    pub actions: Vec<String>,
    pub minutes: u32,
    pub prompt: String,
    pub edited: bool,
}

#[must_use]
pub fn usual(profile: &'static Profile) -> Role {
    Role {
        profile,
        model: String::new(),
        arguments: String::new(),
        actions: profile.actions.iter().map(|action| (*action).to_owned()).collect(),
        minutes: MINUTES,
        prompt: format!(
            "HOW TO WORK\n{}\nHOW TO END\nEnd in one of these ways, then stop:\n{}",
            listed(profile.rules),
            listed(profile.endings)
        ),
        edited: false,
    }
}

pub fn role(profile: &'static Profile, file: Option<&str>) -> Result<Role, Failure> {
    let Some(text) = file else {
        return Ok(usual(profile));
    };
    let mut made = Role {
        edited: true,
        ..usual(profile)
    };
    let lines: Vec<&str> = text.lines().collect();
    let Some(rule) = lines.iter().position(|line| line.trim() == RULE) else {
        made.prompt = text.trim().to_owned() + "\n";
        return Ok(made);
    };
    for line in lines.iter().take(rule).filter(|line| !line.trim().is_empty()) {
        let (name, value) = line.split_once(':').unwrap_or((line, ""));
        let value = value.trim();
        match name.trim() {
            "model" => value.clone_into(&mut made.model),
            "arguments" => value.clone_into(&mut made.arguments),
            "actions" => made.actions = named(value),
            "minutes" => made.minutes = minutes(profile, value)?,
            _ => return Err(unknown(profile, line)),
        }
    }
    let prompt: Vec<&str> = lines.iter().skip(rule + 1).copied().collect();
    made.prompt = prompt.join("\n").trim().to_owned() + "\n";
    Ok(made)
}

pub fn minutes(profile: &Profile, value: &str) -> Result<u32, Failure> {
    if value.is_empty() {
        return Ok(MINUTES);
    }
    value
        .parse::<u32>()
        .ok()
        .filter(|minutes| (1..=MOST_MINUTES).contains(minutes))
        .ok_or_else(|| {
            let message = format!(
                "the file of the {} role says minutes: {value}: write a whole number from 1 to {MOST_MINUTES}",
                profile.name
            );
            Failure::new(Code::Argument, message)
        })
}

#[must_use]
pub fn named(list: &str) -> Vec<String> {
    list.split(',')
        .map(str::trim)
        .filter(|name| !name.is_empty())
        .map(str::to_owned)
        .collect()
}

#[must_use]
pub fn written(role: &Role) -> String {
    format!(
        "model: {}\narguments: {}\nactions: {}\nminutes: {}\n{RULE}\n{}\n",
        role.model.trim(),
        role.arguments.trim(),
        role.actions.join(", "),
        role.minutes,
        role.prompt.trim()
    )
}

#[must_use]
pub fn allows(role: &Role, verb: &str) -> bool {
    role.actions.iter().any(|action| action == verb)
}

#[must_use]
pub fn barred(role: &Role, verb: &str) -> Failure {
    let message = format!(
        "the {} role cannot call hypha {verb}: this run may call {}",
        role.profile.name,
        role.actions.join(", ")
    );
    Failure::new(Code::Refused, message)
}

#[must_use]
pub fn brief(role: &Role, policy: &Policy, name: &str, matter: &str) -> String {
    format!(
        "You are {name}. Hypha started you for one job on this project, and this brief is all you start with: nothing \
         from earlier runs carries over. What you record in Hypha is your result; nobody reads your chat. You have {} \
         min for this job: then Hypha ends your command and every process it started, and each answer from Hypha says \
         how much time is left. Your actions in Hypha are {}: call each as the tool of that name where your harness \
         lists Hypha's tools, and as the command written below where it does not.\n\n{}\n{}\n\n{}",
        role.minutes,
        role.actions.join(", "),
        role.profile.heading,
        matter.trim_end(),
        numbered(&role.prompt, policy)
    )
}

pub fn briefed(command: &[String]) -> Result<(), Failure> {
    let takes = command.iter().any(|word| word.contains(BRIEF) || word.contains(FILE));
    if takes {
        return Ok(());
    }
    Err(Failure::new(
        Code::Argument,
        format!(
            "the command has no place for the brief: write {BRIEF} where the agent's harness takes its prompt, or \
             {FILE} for the path of a file that holds it"
        ),
    ))
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Filling<'a> {
    pub brief: &'a str,
    pub file: &'a str,
    pub tools: &'a str,
    pub model: &'a str,
    pub arguments: &'a str,
}

pub fn filled(command: &[String], filling: &Filling<'_>) -> Result<Vec<String>, Failure> {
    let models = command.iter().any(|word| word.contains(MODEL));
    if models && filling.model.trim().is_empty() {
        return Err(Failure::new(
            Code::Missing,
            format!(
                "the command names {MODEL}, and neither the role nor the project says which model: set the role's \
                 model, or the project's with hypha drive --model <name>"
            ),
        ));
    }
    let mut argv = Vec::new();
    for word in command {
        if word == ARGUMENTS {
            argv.extend(words(filling.arguments));
        } else {
            let placed = word
                .replace(FILE, filling.file)
                .replace(TOOLS, filling.tools)
                .replace(MODEL, filling.model.trim())
                .replace(BRIEF, filling.brief);
            argv.push(placed);
        }
    }
    Ok(argv)
}

#[must_use]
pub fn tools_file(hypha: &str, name: &str, role: &str, run_end: i64) -> String {
    format!(
        "{{\"mcpServers\":{{\"hypha\":{{\"command\":{},\"args\":[\"mcp\"],\"env\":{{\"HYPHA_AGENT\":{},\"HYPHA_ROLE\":{},\
         \"HYPHA_RUN_END\":\"{run_end}\"}}}}}}}}\n",
        quoted(hypha),
        quoted(name),
        quoted(role)
    )
}

fn unknown(profile: &Profile, line: &str) -> Failure {
    let message = format!(
        "the file of the {} role has the line {line:?} above its {RULE} line, which is no setting: write model:, \
         arguments:, actions: or minutes: there, then a line {RULE} and the prompt",
        profile.name
    );
    Failure::new(Code::Argument, message)
}

fn listed(lines: &[&str]) -> String {
    let rows: Vec<String> = lines.iter().map(|line| format!("- {line}")).collect();
    rows.join("\n") + "\n"
}
