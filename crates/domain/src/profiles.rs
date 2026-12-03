use crate::answers::{Code, Failure};

pub const BRIEF: &str = "{brief}";
pub const FILE: &str = "{file}";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Profile {
    pub name: &'static str,
    pub summary: &'static str,
    pub doing: &'static str,
    pub heading: &'static str,
    pub rules: &'static [&'static str],
    pub endings: &'static [&'static str],
}

pub const WORK: Profile = Profile {
    name: "work",
    summary: "Does one ready task and leaves its result",
    doing: "works on",
    heading: "YOUR TASK",
    rules: &[
        "Do this one task. \"done when\" says how anyone can tell that it is finished.",
        "Read before you act: hypha show <id> opens a node named above, hypha find \"<words>\" searches what the \
         project knows.",
        "Too big for one sitting? Add each part with hypha add task \"<part>\" --parent <this task> --criterion \"<how \
         to tell>\", then hand the task back.",
        "Claim no other task, and leave the planning to the planner.",
    ],
    endings: &[
        "finished: hypha conclude --finding \"<what you found or changed, in at most 120 characters>\" --refs <a file \
         or line that shows it>",
        "not finished: hypha conclude --release --done \"<what is done>\" --remaining \"<what remains>\" --uncertain \
         \"<what blocks you>\"",
    ],
};

pub const PLAN: Profile = Profile {
    name: "plan",
    summary: "Adds the next steps of the goals as tasks and works on none of them",
    doing: "plans what comes next",
    heading: "WHAT TO PLAN",
    rules: &[
        "Plan only: add the next steps as tasks, a few broad ones for each goal, each with a criterion.",
        "Read before you plan: hypha show <id> opens a node named above, hypha find \"<words>\" searches what the \
         project knows.",
        "Claim no task, and do none of the work yourself: Hypha hands the tasks to workers.",
    ],
    endings: &[
        "planned: stop once the steps are added",
        "cannot plan: hypha add question \"<what only the human can tell>\" --to human",
    ],
};

pub const PROFILES: [Profile; 2] = [WORK, PLAN];

#[must_use]
pub const fn fitting(holds: bool, plans: bool) -> Option<&'static Profile> {
    match (holds, plans) {
        (true, _) => Some(&WORK),
        (false, true) => Some(&PLAN),
        (false, false) => None,
    }
}

#[must_use]
pub fn brief(profile: &Profile, name: &str, matter: &str) -> String {
    format!(
        "You are {name}. Hypha started you for one job on this project, and this brief is all you start with: nothing \
         from earlier runs carries over. What you record in Hypha is your result; nobody reads your chat.\n\n{}\n{}\n\n\
         HOW TO WORK\n{}\nHOW TO END\nEnd in one of these ways, then stop:\n{}",
        profile.heading,
        matter.trim_end(),
        listed(profile.rules),
        listed(profile.endings)
    )
}

pub fn briefed(command: &[String]) -> Result<(), Failure> {
    if command.iter().any(|word| word.contains(BRIEF) || word.contains(FILE)) {
        return Ok(());
    }
    Err(Failure::new(
        Code::Argument,
        format!(
            "the command takes no brief: put {BRIEF} where your agent's harness takes its prompt, or {FILE} for the \
             path of a file that holds it, as in hypha work a -- <harness> \"Read {FILE} and do what it says\""
        ),
    ))
}

#[must_use]
pub fn filled(command: &[String], brief: &str, file: &str) -> Vec<String> {
    command
        .iter()
        .map(|word| word.replace(FILE, file).replace(BRIEF, brief))
        .collect()
}

fn listed(lines: &[&str]) -> String {
    let rows: Vec<String> = lines.iter().map(|line| format!("- {line}")).collect();
    rows.join("\n") + "\n"
}
