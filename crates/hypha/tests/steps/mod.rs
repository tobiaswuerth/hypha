use hypha_app::Arguments;

use crate::sample::Sample;

pub struct Step {
    pub agent: Option<&'static str>,
    pub arguments: Arguments,
}

fn step(agent: Option<&'static str>, arguments: Arguments) -> Step {
    Step { agent, arguments }
}

fn none() -> Arguments {
    Arguments::default()
}

fn list(items: &[&str]) -> Vec<String> {
    items.iter().map(|item| (*item).to_owned()).collect()
}

pub fn steps(verb: &str, sample: &Sample) -> Vec<Step> {
    reading(verb, sample)
        .or_else(|| writing(verb, sample))
        .or_else(|| setting(verb))
        .unwrap_or_default()
}

fn reading(verb: &str, sample: &Sample) -> Option<Vec<Step>> {
    let (goal, batch, profile) = (&sample.goal, &sample.batch, &sample.profile);
    Some(match verb {
        "init" => vec![step(None, none()), step(None, none())],
        "orient" | "review" => vec![step(Some("a"), none()), step(None, none())],
        "status" => vec![step(None, none()), step(Some("a"), none())],
        "next" => vec![
            step(Some("c"), none()),
            step(Some("c"), none().with("count", 2_i64)),
            step(Some("c"), none().with("task", batch.as_str())),
            step(Some("d"), none().with("task", profile.as_str())),
            step(Some("c"), none().with("task", "t-zzzz")),
        ],
        "show" => vec![
            step(None, none().with("id", profile.as_str())),
            step(None, none().with("id", goal.as_str()).with("provenance", true)),
            step(None, none().with("id", "t-zzzz")),
            step(None, none()),
        ],
        "find" => vec![
            step(None, none().with("query", "import")),
            step(None, none().with("kind", "task").with("status", "open")),
            step(None, none().with("kind", "task").with("limit", 1_i64)),
            step(None, none().with("kind", "nothing")),
        ],
        _ => return None,
    })
}

fn writing(verb: &str, sample: &Sample) -> Option<Vec<Step>> {
    let (goal, batch, profile, bench) = (&sample.goal, &sample.batch, &sample.profile, &sample.bench);
    Some(match verb {
        "add" => vec![
            step(
                Some("a"),
                none()
                    .with("kind", "task")
                    .with("title", "Index the lookups")
                    .with("parent", goal.as_str())
                    .with("criterion", "lookups take under 1 ms")
                    .with("tags", list(&["db"])),
            ),
            step(
                Some("a"),
                none()
                    .with("kind", "finding")
                    .with("title", "Lookups scan the table")
                    .with("refs", list(&["src/lookup.rs#L10-20"])),
            ),
            step(Some("a"), none().with("kind", "task")),
            step(Some("a"), none().with("kind", "idea").with("title", "Unknown kind")),
            step(
                Some("a"),
                none()
                    .with("kind", "task")
                    .with("title", "Orphan")
                    .with("criterion", "it exists")
                    .with("parent", "g-zzzz"),
            ),
        ],
        "update" => vec![
            step(None, none().with("id", bench.as_str()).with("priority", 3_i64)),
            step(
                None,
                none()
                    .with("id", batch.as_str())
                    .with("title", "Batch the inserts by 500"),
            ),
            step(None, none().with("id", batch.as_str()).with("status", "nowhere")),
            step(None, none().with("id", "t-zzzz").with("priority", 1_i64)),
        ],
        "checkpoint" => vec![
            step(
                Some("a"),
                none()
                    .with("done", "profiled the parser")
                    .with("remaining", "profile the index"),
            ),
            step(Some("c"), none().with("done", "nothing claimed")),
            step(Some("a"), none()),
        ],
        "conclude" => vec![
            step(Some("c"), none().with("finding", list(&["no claim"]))),
            step(Some("a"), none()),
            step(
                Some("a"),
                none()
                    .with("finding", list(&["The index rebuild takes 12% of the import time"]))
                    .with("refs", list(&["bench/rebuild.txt"])),
            ),
        ],
        "hint" => vec![
            step(
                None,
                none()
                    .with("text", "Mind the cache\nIt is cold on the first run")
                    .with("to", "all"),
            ),
            step(None, none().with("text", "Check the plan").with("on", profile.as_str())),
            step(None, none().with("text", "Nobody there").with("to", "nobody")),
            step(None, none().with("text", "About nothing").with("on", "t-zzzz")),
        ],
        _ => return None,
    })
}

fn setting(verb: &str) -> Option<Vec<Step>> {
    Some(match verb {
        "drive" => vec![
            step(None, none()),
            step(None, none().with("agents", 2_i64).with("runs", 10_i64)),
            step(None, none().with("start", true).with("pause", true)),
            step(None, none().with("command", "agent --no-prompt")),
            step(None, none().with("agents", 0_i64)),
            step(None, none().with("pause", true)),
            step(None, none().with("use-default", true)),
            step(None, none().with("command", "agent {brief}").with("save-default", true)),
            step(None, none().with("use-default", true).with("agents", 3_i64)),
        ],
        "policy" => vec![
            step(None, none()),
            step(None, none().with("set", list(&["reviews=3"]))),
            step(None, none().with("reset", list(&["reviews"]))),
            step(None, none().with("set", list(&["bogus=1"]))),
            step(
                None,
                none()
                    .with("set", list(&["reviews=3"]))
                    .with("reset", list(&["reviews"])),
            ),
        ],
        "playbook" => vec![
            step(None, none()),
            step(None, none().with("export", "lean")),
            step(None, none().with("export", "lean")),
            step(None, none().with("export", "lean").with("replace", true)),
            step(None, none()),
            step(None, none().with("apply", "lean")),
            step(None, none().with("default", "lean")),
            step(None, none().with("apply", "missing")),
            step(None, none().with("export", "a").with("apply", "b")),
        ],
        "stop" => vec![step(None, none().with("name", "a7")), step(None, none())],
        _ => return None,
    })
}
