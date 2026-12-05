use crate::answers::{Code, Failure};
use crate::drive::words;
use crate::json::quoted;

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
    pub tasks: usize,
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
    tasks: 0,
};

pub const PLAN: Profile = Profile {
    name: "plan",
    summary: "Adds the next steps of the goals as tasks and works on none of them",
    when: "a goal has no open task, or nothing is ready and there is news",
    doing: "plans what comes next",
    heading: "WHAT TO PLAN",
    rules: &[
        "Plan only: add the next steps as tasks, each with a criterion, and do none of the work yourself.",
        "A task is as much as one worker carries through in one run, as HOW says. Where the way is unknown, make it \
         an experiment: what to try, and which result would tell.",
        "Add only tasks that can start now, at most three; say with --after which task waits for which. Later rounds \
         plan on from what these find.",
        "Place each task where it comes from: --from names the findings and tasks that led to it, several when \
         several did, or the goal when it follows from nothing done yet.",
        "An UNFINISHED task did not fit one run: split what remains into parts with --parent <task>, drop it, or leave \
         it whole to have a worker try it again once this round ends.",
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
        "cannot plan: hypha add question \"<what only the human can tell>\" --to human",
    ],
    actions: &["show", "find", "add", "update"],
    tasks: 3,
};

pub const RETHINK: Profile = Profile {
    name: "rethink",
    summary: "Checks a goal whose tasks are all settled, and finds other ways when it is not reached",
    when: "every task of a goal is settled and the goal is still open",
    doing: "checks the goals and thinks of other ways",
    heading: "WHERE THE GOALS STAND",
    rules: &[
        "Check each goal against its criterion with your own eyes: read the findings, open the files, run what shows \
         it.",
        "Reached? Mark it: hypha update <goal> --status met. A goal with a check is marked met by Hypha once its \
         check passes: for one, add a finding with what should make the check pass.",
        "Not reached? Say what is missing, name at least three different ways to get there that the settled tasks \
         did not try, and add the most promising as tasks, at most three, each as much as one worker carries through \
         in one run, with a criterion, and with --from the findings and tasks that led to it.",
        "Read before you decide: hypha show <id> opens a node named above, hypha find \"<words>\" searches what the \
         project knows.",
        "Claim no task, and do none of the work yourself: Hypha hands the tasks to workers.",
    ],
    endings: &[
        "reached: stop once the goal is marked met",
        "not reached: stop once the new tasks are added",
        "cannot tell: hypha add question \"<what only the human can tell>\" --to human",
    ],
    actions: &["show", "find", "add", "update"],
    tasks: 3,
};

pub const REVIEW: Profile = Profile {
    name: "review",
    summary: "Checks the findings of other runs against their evidence",
    when: "a finding of a settled task is not verified yet, and fewer than two reviews left it open",
    doing: "reviews findings",
    heading: "WHAT TO REVIEW",
    rules: &[
        "Check each finding yourself: open its refs, read the files, run the test or command that shows it. Its \
         author's word is no evidence.",
        "It holds: hypha update <finding> --status verified.",
        "It does not hold: hypha update <finding> --status retracted --reason \"<what you saw instead>\".",
        "Change no file of the project, and do none of the work yourself: a planner reads what you retract.",
    ],
    endings: &["reviewed: stop once every finding above is verified or retracted"],
    actions: &["show", "find", "update"],
    tasks: 0,
};

pub const TIDY: Profile = Profile {
    name: "tidy",
    summary: "Merges duplicate findings, drops moot tasks and settles contradictions when the graph gets messy",
    when: "the graph holds five items to tidy, nothing else is due and the graph changed since the last tidy run",
    doing: "tidies the graph",
    heading: "WHAT TO TIDY",
    rules: &[
        "Tidy only what is listed, and read each node before you change it: hypha show <id> opens it, with its refs.",
        "A set of duplicates: merge it into one finding that keeps the evidence of all of them: hypha add finding \
         \"<merged title>\" --refs <the refs of all of them> --link supersedes:<each of them>. If Hypha refuses the \
         title as similar to a finding outside the set, add --distinct.",
        "A moot task: hypha update <task> --status dropped --reason \"<why it is moot>\".",
        "A contradiction: read both sides and their refs, and retract the one that the evidence does not hold: hypha \
         update <id> --status retracted --reason \"<what the evidence shows>\". Leave it when you are unsure.",
        "Change at most 20 nodes in one run, and never retract or supersede a node you did not read: the next run \
         lists what is left. Each change goes through these commands, so Hypha keeps it and it can be undone.",
        "Add no task, and do none of the work of a task.",
    ],
    endings: &[
        "tidied: stop once each set is merged, each moot task dropped and each contradiction settled or left",
        "nothing to tidy: stop when none of the items listed holds up when you read it",
    ],
    actions: &["show", "find", "add", "update"],
    tasks: 0,
};

pub const PROFILES: [Profile; 5] = [PLAN, WORK, REVIEW, RETHINK, TIDY];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Occasion {
    Task,
    Review,
    Plan,
    Rethink,
    Tidy,
}

#[must_use]
pub const fn fitting(occasion: Occasion) -> &'static Profile {
    match occasion {
        Occasion::Task => &WORK,
        Occasion::Review => &REVIEW,
        Occasion::Plan => &PLAN,
        Occasion::Rethink => &RETHINK,
        Occasion::Tidy => &TIDY,
    }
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
pub fn brief(role: &Role, name: &str, matter: &str) -> String {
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
        role.prompt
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
pub fn tools_file(hypha: &str, name: &str, role: &str) -> String {
    format!(
        "{{\"mcpServers\":{{\"hypha\":{{\"command\":{},\"args\":[\"mcp\"],\"env\":{{\"HYPHA_AGENT\":{},\"HYPHA_ROLE\":{}}}}}}}}}\n",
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
