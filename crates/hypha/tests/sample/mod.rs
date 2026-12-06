use std::error::Error;
use std::fs;
use std::path::PathBuf;

use hypha_app::{
    ADD, Arguments, CHECKPOINT, CLI_LEASE_SECONDS, CONCLUDE, Call, Failure, HINT, INIT, NEXT, Setting, Verb, perform,
};
use hypha_testkit::fresh;

pub const NOW: i64 = 1_767_225_600;
pub const ENTROPY: u64 = 11;

pub struct Sample {
    pub folder: PathBuf,
    pub home: PathBuf,
    pub goal: String,
    pub batch: String,
    pub profile: String,
    pub bench: String,
}

pub fn act(verb: &Verb, sample: &Sample, agent: Option<&str>, arguments: Arguments) -> Result<String, Failure> {
    let setting = Setting {
        directory: sample.folder.clone(),
        agent: agent.map(str::to_owned),
        role: None,
        lease: CLI_LEASE_SECONDS,
        run_end: None,
        home: sample.home.clone(),
    };
    perform(verb, &Call::new(setting, NOW, ENTROPY, arguments))
}

fn added(
    sample: &Sample,
    agent: Option<&str>,
    kind: &str,
    title: &str,
    more: Arguments,
) -> Result<String, Box<dyn Error>> {
    let answer = act(&ADD, sample, agent, more.with("kind", kind).with("title", title))?;
    let id = answer.split_whitespace().nth(1).ok_or("no id in the answer")?;
    Ok(id.to_owned())
}

pub fn bare(name: &str) -> Result<Sample, Box<dyn Error>> {
    let folder = fresh!(name)?;
    let home = folder.join("home");
    fs::create_dir_all(&home)?;
    Ok(Sample {
        folder,
        home,
        goal: String::new(),
        batch: String::new(),
        profile: String::new(),
        bench: String::new(),
    })
}

pub fn project(name: &str) -> Result<Sample, Box<dyn Error>> {
    let mut sample = bare(name)?;
    act(&INIT, &sample, None, Arguments::default())?;
    let fast = Arguments::default().with("criterion", "a 10k-row import takes under 2 s");
    sample.goal = added(&sample, None, "goal", "Cut the import time below 2 s", fast)?;
    let documented = Arguments::default().with("criterion", "the README explains the import");
    added(&sample, None, "goal", "Document the importer", documented)?;
    sample.batch = added(&sample, None, "task", "Batch the inserts", under(&sample))?;
    let waits = under(&sample).with("blocks", vec![sample.batch.clone()]);
    sample.profile = added(&sample, None, "task", "Profile the importer", waits)?;
    let urgent = under(&sample).with("priority", 1_i64);
    sample.bench = added(&sample, None, "task", "Write the benchmark", urgent)?;
    let logs = Arguments::default()
        .with("area", "ops")
        .with("criterion", "no log line repeats");
    added(&sample, None, "task", "Tidy the logs", logs)?;
    work(&sample)?;
    Ok(sample)
}

fn under(sample: &Sample) -> Arguments {
    Arguments::default()
        .with("parent", sample.goal.as_str())
        .with("area", "import")
        .with("criterion", "the import benchmark passes")
}

fn work(sample: &Sample) -> Result<(), Box<dyn Error>> {
    claim(sample, "a", &sample.profile)?;
    let notes = Arguments::default()
        .with("done", "timed the parser and the inserts")
        .with("remaining", "profile the index rebuild");
    act(&CHECKPOINT, sample, Some("a"), notes)?;
    claim(sample, "b", &sample.bench)?;
    let concluded = Arguments::default()
        .with(
            "finding",
            vec!["Row-by-row inserts take 80% of the import time".to_owned()],
        )
        .with("refs", vec!["bench/import_10k.txt".to_owned()]);
    act(&CONCLUDE, sample, Some("b"), concluded)?;
    let plain = Arguments::default;
    added(sample, None, "finding", "The parser allocates per cell", plain())?;
    added(sample, None, "hypothesis", "Batching halves the import time", plain())?;
    added(sample, None, "decision", "Keep SQLite for the cache", plain())?;
    let asked = plain().with("to", "human");
    added(
        sample,
        Some("a"),
        "question",
        "Which database do we target first?",
        asked,
    )?;
    let hint = plain().with("text", "Look at the parser first").with("to", "a");
    act(&HINT, sample, None, hint)?;
    Ok(())
}

fn claim(sample: &Sample, agent: &str, task: &str) -> Result<(), Box<dyn Error>> {
    act(&NEXT, sample, Some(agent), Arguments::default().with("task", task))?;
    Ok(())
}
