mod common;

use std::collections::BTreeSet;
use std::error::Error;
use std::path::{Path, PathBuf};
use std::sync::Barrier;
use std::thread;

use common::{hypha, said};
use hypha_app::{CLI_LEASE_SECONDS, Setting, integrity};
use hypha_testkit::fresh;

type Failed = Box<dyn Error + Send + Sync>;

const AGENTS: [&str; 8] = ["ash", "birch", "cedar", "elm", "fir", "hazel", "larch", "oak"];
const TASKS: usize = 48;
const NOTHING_READY: &str = "nothing ready";
const PLANNER: &str = "the planning lease is yours";
const BUSY: &str = "stayed busy with other calls for 5 s, so this call wrote nothing: try again";
const MOST_BUSY: usize = 5;

#[derive(Debug)]
struct Claimed {
    task: String,
    fence: String,
}

struct Run {
    claimed: Vec<Claimed>,
    last: String,
}

struct Agent<'a> {
    folder: &'a Path,
    name: &'a str,
    busy: usize,
}

fn ask(folder: &Path, agent: Option<&str>, arguments: &[&str]) -> Result<String, Failed> {
    let (succeeded, told, complained) = said(&hypha(folder, agent).args(arguments).output()?);
    if !succeeded {
        return Err(format!("hypha {} failed: {complained}", arguments.join(" ")).into());
    }
    Ok(told)
}

impl Agent<'_> {
    fn ask(&mut self, arguments: &[&str]) -> Result<String, Failed> {
        loop {
            let (succeeded, told, complained) = said(&hypha(self.folder, Some(self.name)).args(arguments).output()?);
            if succeeded {
                return Ok(told);
            }
            if !complained.contains(BUSY) || self.busy == MOST_BUSY {
                let tries = self.busy;
                return Err(format!("hypha {} failed after {tries} busy: {complained}", arguments.join(" ")).into());
            }
            self.busy += 1;
        }
    }
}

fn first_id(answer: &str, prefix: &str) -> Result<String, Failed> {
    let id = answer
        .strip_prefix(prefix)
        .and_then(|rest| rest.split_whitespace().next())
        .ok_or_else(|| format!("no id after {prefix:?} in {answer}"))?;
    Ok(id.to_owned())
}

fn claim(answer: &str) -> Option<Claimed> {
    let words: Vec<&str> = answer.lines().next()?.split(' ').collect();
    let ["claimed", task, "with", "fence", fence] = words.as_slice() else {
        return None;
    };
    Some(Claimed {
        task: (*task).to_owned(),
        fence: (*fence).to_owned(),
    })
}

fn work(folder: &Path, name: &str, start: &Barrier) -> Result<Run, Failed> {
    let mut agent = Agent { folder, name, busy: 0 };
    start.wait();
    let mut claimed = Vec::new();
    for _ in 0..=TASKS {
        let answer = agent.ask(&["next", "--claim"])?;
        if answer.starts_with(NOTHING_READY) {
            return Ok(Run { claimed, last: answer });
        }
        let taken =
            claim(&answer).ok_or_else(|| format!("{name} got neither a claim nor {NOTHING_READY}: {answer}"))?;
        let concluded = agent.ask(&["conclude", "--nothing", "race"])?;
        if !concluded.starts_with(&format!("concluded {} task done", taken.task)) {
            return Err(format!("{name} concluded something else than {}: {concluded}", taken.task).into());
        }
        claimed.push(taken);
    }
    Err(format!("{name} still found work after {TASKS} tasks").into())
}

fn prepare(folder: &Path) -> Result<(), Failed> {
    ask(folder, None, &["init"])?;
    let added = ask(
        folder,
        None,
        &["add", "goal", "Every task is done", "--criterion", "no task is open"],
    )?;
    let goal = first_id(&added, "added ")?;
    for number in 1..=TASKS {
        let title = format!("Race task {number}");
        let added = [
            "add",
            "task",
            &title,
            "--parent",
            &goal,
            "--criterion",
            "it is done",
            "--distinct",
        ];
        ask(folder, None, &added)?;
    }
    Ok(())
}

#[test]
fn eight_agents_racing_for_forty_eight_tasks_claim_each_exactly_once() -> Result<(), Failed> {
    let folder = fresh!("race")?;
    prepare(&folder)?;
    let start = Barrier::new(AGENTS.len());
    let runs: Vec<Result<Run, Failed>> = thread::scope(|scope| {
        let workers: Vec<_> = AGENTS
            .iter()
            .map(|agent| {
                let (folder, start) = (&folder, &start);
                scope.spawn(move || work(folder, agent, start))
            })
            .collect();
        workers
            .into_iter()
            .map(|worker| worker.join().unwrap_or_else(|_| Err("a worker stopped short".into())))
            .collect()
    });
    let runs: Vec<Run> = runs.into_iter().collect::<Result<_, _>>()?;
    let claims: Vec<&Claimed> = runs.iter().flat_map(|run| &run.claimed).collect();
    let tasks: BTreeSet<&str> = claims.iter().map(|claimed| claimed.task.as_str()).collect();
    assert_eq!((claims.len(), tasks.len()), (TASKS, TASKS), "{claims:?}");
    let fences: BTreeSet<&str> = claims.iter().map(|claimed| claimed.fence.as_str()).collect();
    assert_eq!(fences, BTreeSet::from(["1"]));
    let planners = runs.iter().filter(|run| run.last.contains(PLANNER)).count();
    assert_eq!(planners, 1);
    let done = ask(
        &folder,
        None,
        &["find", "--kind", "task", "--status", "done", "--limit", "100"],
    )?;
    assert!(done.starts_with(&format!("found {TASKS} nodes\n")), "{done}");
    let open = ask(&folder, None, &["find", "--kind", "task", "--status", "open"])?;
    assert!(open.starts_with("no node matches"), "{open}");
    let setting = Setting {
        directory: folder,
        agent: None,
        role: None,
        lease: CLI_LEASE_SECONDS,
        run_end: None,
        home: PathBuf::new(),
    };
    assert_eq!(integrity(&setting)?, ["ok"]);
    Ok(())
}
