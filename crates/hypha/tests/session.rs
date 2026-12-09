mod common;

use std::error::Error;
use std::path::Path;

use common::{hypha, said};
use hypha_testkit::fresh;

struct Project<'folder> {
    folder: &'folder Path,
    goal: String,
    parse: String,
    load: String,
}

impl Project<'_> {
    fn ask(&self, agent: Option<&str>, arguments: &[&str]) -> Result<String, Box<dyn Error>> {
        ask(self.folder, agent, arguments)
    }
}

fn ask(folder: &Path, agent: Option<&str>, arguments: &[&str]) -> Result<String, Box<dyn Error>> {
    let (succeeded, told, complained) = said(&hypha(folder, agent).args(arguments).output()?);
    if !succeeded {
        return Err(format!("hypha {} failed: {complained}", arguments.join(" ")).into());
    }
    Ok(told)
}

fn id_after(answer: &str, prefix: &str) -> Result<String, Box<dyn Error>> {
    let id = answer
        .strip_prefix(prefix)
        .and_then(|rest| rest.split_whitespace().next())
        .ok_or_else(|| format!("no id after {prefix:?} in {answer}"))?;
    Ok(id.to_owned())
}

fn has(answer: &str, lines: &[&str]) -> Result<(), Box<dyn Error>> {
    let missing: Vec<&&str> = lines.iter().filter(|line| !answer.contains(**line)).collect();
    if missing.is_empty() {
        Ok(())
    } else {
        Err(format!("{missing:?} not in:\n{answer}").into())
    }
}

fn plan(folder: &Path) -> Result<Project<'_>, Box<dyn Error>> {
    ask(folder, None, &["init"])?;
    let empty = ask(folder, Some("a"), &["orient"])?;
    has(
        &empty,
        &[
            "YOU        agent a\n",
            "GOAL       none open: only the human sets goals: ask for one ",
        ],
    )?;
    let goal = [
        "add",
        "goal",
        "Tables reach the warehouse",
        "--criterion",
        "every sample table loads",
    ];
    let goal = id_after(&ask(folder, None, &goal)?, "added ")?;
    let parse = [
        "add",
        "task",
        "Parse tables",
        "--parent",
        &goal,
        "--criterion",
        "every sample table parses",
        "--area",
        "ingest",
        "--priority",
        "1",
    ];
    let parse = id_after(&ask(folder, None, &parse)?, "added ")?;
    let load = [
        "add",
        "task",
        "Load rows",
        "--parent",
        &goal,
        "--criterion",
        "every parsed row loads",
        "--area",
        "load",
        "--after",
        &parse,
    ];
    let load = id_after(&ask(folder, None, &load)?, "added ")?;
    Ok(Project {
        folder,
        goal,
        parse,
        load,
    })
}

fn start(project: &Project<'_>) -> Result<(), Box<dyn Error>> {
    let Project { goal, parse, load, .. } = project;
    let briefed = project.ask(Some("b"), &["orient"])?;
    let aim = format!("GOAL       {goal} open \"Tables reach the warehouse\" · when: every sample table loads");
    let ready = format!("READY      {parse} p1 · unblocks 1 \"Parse tables\"\n");
    has(&briefed, &[&aim, "0 of 2 tasks settled", &ready])?;
    let claimed = project.ask(Some("a"), &["next", "--claim"])?;
    has(
        &claimed,
        &[
            &format!("claimed {parse} with fence 1\n"),
            "SINCE YOUR LAST CALL  + 1 goal, 2 tasks",
        ],
    )?;
    let planning = project.ask(Some("b"), &["next", "--claim"])?;
    let lease = "nothing ready: you plan what comes next, the planning lease is yours (10 min left)\n";
    let holder = format!("a on {parse} \"Parse tables\" · ");
    has(&planning, &[lease, &holder, &format!(": {load} waits on it\n")])
}

fn parse(project: &Project<'_>) -> Result<(), Box<dyn Error>> {
    let Project { parse, load, .. } = project;
    let notes = ["checkpoint", "--done", "read the samples", "--remaining", "merge cells"];
    let saved = project.ask(Some("a"), &notes)?;
    has(&saved, &[&format!("saved checkpoint 1 of {parse} · lease ")])?;
    let hinted = project.ask(None, &["hint", "Mind rotated pages", "--on", parse])?;
    has(&hinted, &["\nto a\n"])?;
    let oriented = project.ask(Some("a"), &["orient"])?;
    let holding = format!("           holding {parse} \"Parse tables\" · claimed ");
    let checkpoint = "           last checkpoint just now · done: read the samples · remaining: merge cells\n";
    let hint = " hint from human: \"Mind rotated pages\"\n";
    has(&oriented, &[&holding, checkpoint, "SINCE YOUR LAST CALL  ! h-", hint])?;
    let finding = [
        "conclude",
        "--finding",
        "Rotated pages need a turn",
        "--refs",
        "samples/b.pdf#p1",
    ];
    let concluded = project.ask(Some("a"), &finding)?;
    let done = format!("concluded {parse} task done v3 p1 \"Parse tables\"\n");
    let found = " finding stated ingest \"Rotated pages need a turn\"\n";
    let ready = format!("ready now  {load} task open load \"Load rows\"\n");
    has(&concluded, &[&done, "findings   f-", found, &ready])
}

fn load(project: &Project<'_>) -> Result<String, Box<dyn Error>> {
    let load = &project.load;
    let taken = project.ask(Some("b"), &["next", "--claim"])?;
    has(&taken, &[&format!("claimed {load} with fence 1\n"), "+ 1 finding"])?;
    let question = ["add", "question", "Which schema takes the rows?", "--to", "human"];
    let asked = project.ask(Some("b"), &question)?;
    has(
        &asked,
        &[&format!("from your claim {load}: derived_from {load}, area load\n")],
    )?;
    let question = id_after(&asked, "added ")?;
    let status = project.ask(None, &["status"])?;
    let working = format!("AGENTS     b on {load} \"Load rows\" · no checkpoint · ");
    let needs = format!("NEEDS YOU  {question} \"Which schema takes the rows?\" asked by b: hypha add decision ");
    has(
        &status,
        &[
            &working,
            " · last call just now\n           a · no claim · last call just now\n",
            &needs,
            " to a: delivered just now\n",
            "SINCE YOUR LAST CALL  first call of human",
        ],
    )?;
    Ok(question)
}

fn finish(project: &Project<'_>, question: &str) -> Result<(), Box<dyn Error>> {
    let Project { goal, load, .. } = project;
    let answer = [
        "add",
        "decision",
        "Rows go to staging",
        "--link",
        &format!("answers:{question}"),
    ];
    let decided = project.ask(None, &answer)?;
    has(&decided, &[&format!("effects    {question} answered\n")])?;
    let ended = project.ask(Some("b"), &["conclude", "--nothing", "the warehouse was down"])?;
    let done = format!("concluded {load} task done v3 p2 \"Load rows\"\n");
    let nothing = " finding stated load \"No result: the warehouse was down\"\n";
    let met = format!("then hypha update {goal} --status met\n");
    let answered = format!("SINCE YOUR LAST CALL  ! {question} moved by human: open -> answered: ");
    has(&ended, &[&done, nothing, &met, &answered])?;
    let looked = project.ask(None, &["status"])?;
    let closed = format!("SINCE YOUR LAST CALL  ! {load} concluded by b: claimed -> done\n");
    has(&looked, &["NEEDS YOU  f-", &closed, "+ 1 finding"])
}

#[test]
fn two_agents_and_the_human_work_through_a_goal_on_the_command_line() -> Result<(), Box<dyn Error>> {
    let folder = fresh!("session")?;
    let project = plan(&folder)?;
    start(&project)?;
    parse(&project)?;
    let question = load(&project)?;
    finish(&project, &question)
}
