mod sample;
mod steps;

use std::collections::BTreeSet;
use std::env;
use std::error::Error;
use std::fmt::Write;
use std::fs;
use std::path::PathBuf;

use hypha_app::{Arguments, Form, VERBS, Verb};
use hypha_mcp::tool;
use sample::{Sample, act, bare, project};
use steps::steps;

const ACCEPT: &str = "HYPHA_ACCEPT";
const FOLDER: &str = "tests/contracts";

fn snapshots() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(FOLDER)
}

fn shown(arguments: &Arguments) -> String {
    let given: Vec<String> = arguments
        .names()
        .filter_map(|name| arguments.get(name).map(|value| format!("--{name} {value}")))
        .collect();
    given.join(" ")
}

fn form(parameter: &Form) -> String {
    match parameter {
        Form::Choice(choices) => format!("one of {}", choices.join(", ")),
        other => format!("{other:?}").to_lowercase(),
    }
}

fn described(verb: &Verb) -> Result<String, Box<dyn Error>> {
    let mut text = format!("verb {}\nsummary: {}\n", verb.name, verb.summary);
    writeln!(
        text,
        "agents: {}\ntail: {:?}\nopening: {:?}",
        verb.agents, verb.tail, verb.opening
    )?;
    for parameter in verb.parameters {
        let marks = [(parameter.positional, " positional"), (parameter.required, " required")];
        let marks: String = marks.iter().filter(|(on, _)| *on).map(|(_, mark)| *mark).collect();
        writeln!(
            text,
            "parameter {} ({}{marks}): {}",
            parameter.name,
            form(&parameter.form),
            parameter.summary
        )?;
    }
    if verb.agents {
        let schema = serde_json::to_string_pretty(&*tool(verb).input_schema)?;
        writeln!(text, "tool schema:\n{schema}")?;
    }
    Ok(text)
}

fn cleaned(text: &str, sample: &Sample) -> String {
    let mut text = text.to_owned();
    for (folder, name) in [(&sample.home, "<home>"), (&sample.folder, "<project>")] {
        let shown = folder.display().to_string();
        text = text.replace(&shown, name).replace(&shown.replace('\\', "/"), name);
    }
    let text = forward(&text);
    match sqlite_version(&text) {
        Some(version) => text.replace(&version, "SQLite <version>"),
        None => text,
    }
}

fn forward(text: &str) -> String {
    let lines: Vec<String> = text
        .split('\n')
        .map(|line| {
            let words: Vec<String> = line
                .split(' ')
                .map(|word| {
                    if word.starts_with("<project>") || word.starts_with("<home>") {
                        word.replace('\\', "/")
                    } else {
                        word.to_owned()
                    }
                })
                .collect();
            words.join(" ")
        })
        .collect();
    lines.join("\n")
}

fn sqlite_version(text: &str) -> Option<String> {
    let rest = text.get(text.find("SQLite ")?..)?;
    Some(rest.get(..rest.find(')')?)?.to_owned())
}

fn recorded(verb: &Verb) -> Result<String, Box<dyn Error>> {
    let sample = if verb.name == "init" {
        bare("contract-init")?
    } else {
        project(&format!("contract-{}", verb.name))?
    };
    let mut text = described(verb)?;
    for step in steps(verb.name, &sample) {
        let agent = step
            .agent
            .map_or_else(|| "the human".to_owned(), |name| format!("agent {name}"));
        let call = format!("{} {}", verb.name, shown(&step.arguments));
        writeln!(text, "\ncall as {agent}: {}", call.trim_end())?;
        match act(verb, &sample, step.agent, step.arguments) {
            Ok(answer) => writeln!(text, "answer:\n{}", answer.trim_end())?,
            Err(refused) => writeln!(text, "refused:\n{refused}")?,
        }
    }
    Ok(cleaned(&text, &sample))
}

fn names() -> BTreeSet<String> {
    VERBS.iter().map(|verb| verb.name.to_owned()).collect()
}

#[test]
fn each_verb_answers_as_its_snapshot_says() -> Result<(), Box<dyn Error>> {
    for verb in &VERBS {
        let seen = recorded(verb)?;
        let path = snapshots().join(format!("{}.txt", verb.name));
        if env::var_os(ACCEPT).is_some() {
            fs::write(&path, &seen)?;
        }
        let kept = fs::read_to_string(&path).unwrap_or_default();
        assert!(
            kept == seen,
            "{} is not what {} answers now: check the change, then accept it with {ACCEPT}=1 cargo test -p hypha --test contracts and read the diff\n{seen}",
            path.display(),
            verb.name
        );
    }
    Ok(())
}

#[test]
fn every_verb_has_a_snapshot_and_every_snapshot_a_verb() -> Result<(), Box<dyn Error>> {
    let mut kept = BTreeSet::new();
    for entry in fs::read_dir(snapshots())? {
        let path = entry?.path();
        if path.extension().is_some_and(|extension| extension == "txt") {
            kept.insert(
                path.file_stem()
                    .ok_or("a snapshot without a name")?
                    .to_string_lossy()
                    .into_owned(),
            );
        }
    }
    let verbs = names();
    let missing: Vec<&String> = verbs.difference(&kept).collect();
    let stray: Vec<&String> = kept.difference(&verbs).collect();
    assert!(
        missing.is_empty() && stray.is_empty(),
        "verbs without a snapshot: {missing:?}; snapshots that name no verb: {stray:?}: run {ACCEPT}=1 cargo test -p hypha --test contracts and read the diff, and delete a snapshot whose verb is gone"
    );
    Ok(())
}
