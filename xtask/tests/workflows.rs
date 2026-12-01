use std::collections::BTreeMap;
use std::error::Error;
use std::fs;
use std::path::{Path, PathBuf};

use xtask::pinned::steers;
use xtask::scan::words;

const FOLDER: &str = ".github/workflows";
const WORKFLOW: &str = ".github/workflows/ci.yml";
const JOBS: &str = "jobs:";
const GATES: &str = "gates";
const NEEDS: &str = "needs:";
const ITEM: &str = "- ";
const COMMENT: &str = " #";
const RUN: &str = "run:";
const USES: &str = "uses:";
const CONDITION: &str = "if:";
const TOLERANT: &str = "continue-on-error";
const GATED: &str = "cargo xtask gate";
const AND: &str = "&&";
const LOCAL: &str = "./";
const SHA: usize = 40;

struct Job<'text> {
    name: &'text str,
    lines: Vec<&'text str>,
}

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..")
}

fn bare(line: &str) -> &str {
    line.split_once(COMMENT).map_or(line, |(code, _)| code).trim_end()
}

fn indent(line: &str) -> usize {
    line.len() - line.trim_start().len()
}

fn meaningful(line: &str) -> bool {
    !line.trim_start().is_empty() && !line.trim_start().starts_with('#')
}

fn valued<'line>(line: &'line str, key: &str) -> Option<&'line str> {
    let line = line.trim();
    line.strip_prefix(ITEM).unwrap_or(line).strip_prefix(key).map(str::trim)
}

fn jobs(workflow: &str) -> Vec<Job<'_>> {
    let lines: Vec<&str> = workflow
        .lines()
        .skip_while(|line| bare(line) != JOBS)
        .skip(1)
        .filter(|line| meaningful(line))
        .take_while(|line| indent(line) > 0)
        .map(bare)
        .collect();
    let depth = lines.first().map_or(0, |line| indent(line));
    let mut jobs: Vec<Job<'_>> = Vec::new();
    for line in lines {
        if indent(line) == depth {
            let name = line.trim().trim_end_matches(':');
            jobs.push(Job {
                name,
                lines: Vec::new(),
            });
        } else if let Some(job) = jobs.last_mut() {
            job.lines.push(line.trim());
        }
    }
    jobs
}

fn needs<'text>(job: &Job<'text>) -> Vec<&'text str> {
    let mut lines = job.lines.iter().skip_while(|line| !line.starts_with(NEEDS));
    let value = lines
        .next()
        .and_then(|line| line.strip_prefix(NEEDS))
        .map_or("", str::trim);
    match value.strip_prefix('[').and_then(|list| list.strip_suffix(']')) {
        Some(list) => list.split(',').map(str::trim).filter(|need| !need.is_empty()).collect(),
        None if value.is_empty() => lines.map_while(|line| line.strip_prefix(ITEM)).map(str::trim).collect(),
        None => vec![value],
    }
}

fn results<'text>(job: &Job<'text>) -> BTreeMap<&'text str, &'text str> {
    job.lines
        .iter()
        .filter_map(|line| {
            let (variable, value) = line.split_once(':')?;
            let held = value.trim().strip_prefix("${{")?.strip_suffix("}}")?.trim();
            let needed = held.strip_prefix("needs.")?.strip_suffix(".result")?;
            Some((needed, variable.trim()))
        })
        .collect()
}

fn unheld(workflow: &str) -> Vec<String> {
    let jobs = jobs(workflow);
    let gates = jobs.iter().find(|job| job.name == GATES);
    let needed = gates.map_or_default(needs);
    let variables = gates.map_or_default(results);
    let parts: Vec<&str> = gates
        .into_iter()
        .flat_map(|job| job.lines.iter().filter_map(|line| valued(line, RUN)))
        .flat_map(|run| run.split(AND).map(str::trim))
        .collect();
    let test = |variable: &str| format!("test \"${variable}\" = success");
    let unchecked = jobs.iter().filter(|job| job.name != GATES).flat_map(|job| {
        let name = job.name;
        let unneeded = (!needed.contains(&name)).then(|| {
            format!(
                "{WORKFLOW}: {GATES} does not need {name}, so a pull request merges without it: \
                 add {name} to needs of {GATES}"
            )
        });
        let tested = variables
            .get(name)
            .is_some_and(|variable| parts.contains(&test(variable).as_str()));
        let untested = (!tested).then(|| {
            format!(
                "{WORKFLOW}: {GATES} passes whatever {name} answers: give its step a variable of \
                 needs.{name}.result and run test \"$<variable>\" = success"
            )
        });
        unneeded.into_iter().chain(untested)
    });
    let idle = parts
        .iter()
        .filter(|part| !variables.values().any(|variable| **part == test(variable)))
        .map(|part| {
            format!(
                "{WORKFLOW}: {GATES} runs {part}, which holds no job to success: run only test \"$<variable>\" = \
                 success for each job, joined by {AND}"
            )
        });
    unchecked.chain(idle).collect()
}

fn ungated(workflow: &str) -> Vec<String> {
    let jobs = jobs(workflow);
    let gating = jobs
        .iter()
        .find(|job| job.lines.iter().any(|line| valued(line, RUN) == Some(GATED)));
    match gating {
        None => vec![format!(
            "{WORKFLOW}: no job runs {GATED}, so a pull request merges unchecked: add the step run: {GATED}"
        )],
        Some(job) if job.lines.iter().any(|line| valued(line, CONDITION).is_some()) => vec![format!(
            "{WORKFLOW}: {} runs only on a condition, so the gate may be skipped: remove its if:",
            job.name
        )],
        Some(_) => Vec::new(),
    }
}

fn loosened(path: &str, workflow: &str) -> Vec<String> {
    workflow
        .lines()
        .map(bare)
        .flat_map(|line| {
            let tolerant = line
                .contains(TOLERANT)
                .then(|| format!("{path}: {TOLERANT} lets a job pass while it fails: remove it"));
            let steering = words(line)
                .filter(|word| steers(word))
                .map(|word| format!("{path}: {word} can loosen the lint table or the tested build in CI: remove it"));
            tolerant.into_iter().chain(steering).collect::<Vec<String>>()
        })
        .collect()
}

fn unpinned(path: &str, workflow: &str) -> Vec<String> {
    workflow
        .lines()
        .filter_map(|line| {
            let action = valued(bare(line), USES)?;
            let pinned = action
                .rsplit_once('@')
                .is_some_and(|(_, sha)| sha.len() == SHA && sha.chars().all(|digit| digit.is_ascii_hexdigit()));
            let held = action.starts_with(LOCAL) || (pinned && line.contains(COMMENT));
            (!held).then(|| {
                format!(
                    "{path}: {action} is no full commit SHA with its tag as a comment, so it can move: \
                     write uses: <action>@<40-character SHA>  # <tag>"
                )
            })
        })
        .collect()
}

fn yaml(lines: &[&str]) -> String {
    format!("{}\n", lines.join("\n"))
}

fn workflows() -> Result<Vec<(String, String)>, Box<dyn Error>> {
    let mut workflows = Vec::new();
    for entry in fs::read_dir(root().join(FOLDER))? {
        let name = entry?.file_name().to_string_lossy().into_owned();
        let path = format!("{FOLDER}/{name}");
        let text = fs::read_to_string(root().join(&path))?;
        workflows.push((path, text));
    }
    Ok(workflows)
}

#[test]
fn the_gates_job_of_ci_needs_every_other_job_and_tests_its_result() -> Result<(), Box<dyn Error>> {
    let workflow = fs::read_to_string(root().join(WORKFLOW))?;
    let names: Vec<&str> = jobs(&workflow).iter().map(|job| job.name).collect();
    assert!(
        names.contains(&GATES) && names.len() > 1,
        "{WORKFLOW} has the jobs {names:?}: keep the one required check {GATES} beside the jobs it needs"
    );
    assert_eq!(unheld(&workflow), Vec::<String>::new());
    assert_eq!(ungated(&workflow), Vec::<String>::new());
    Ok(())
}

#[test]
fn every_workflow_pins_its_actions_and_loosens_nothing() -> Result<(), Box<dyn Error>> {
    let workflows = workflows()?;
    assert!(
        workflows.iter().any(|(path, _)| path == WORKFLOW),
        "{FOLDER} lacks {WORKFLOW}"
    );
    for (path, workflow) in &workflows {
        assert_eq!(unpinned(path, workflow), Vec::<String>::new());
        assert_eq!(loosened(path, workflow), Vec::<String>::new());
    }
    Ok(())
}

#[test]
fn a_job_the_gates_job_leaves_out_is_named_with_its_fix() {
    let workflow = &yaml(&[
        "on: push",
        "jobs:",
        "  build:",
        "    runs-on: x",
        "",
        "  # docs too",
        "  docs:  # late",
        "    steps: []",
        "  gates:",
        "    needs:",
        "      - build",
        "    steps:",
        "      - env:",
        "          BUILD: ${{ needs.build.result }}",
        "        run: test \"$BUILD\" = success",
        "env: {}",
    ]);
    let unneeded = format!(
        "{WORKFLOW}: gates does not need docs, so a pull request merges without it: add docs to needs of gates"
    );
    let untested = |name: &str| {
        format!(
            "{WORKFLOW}: gates passes whatever {name} answers: give its step a variable of needs.{name}.result and \
             run test \"$<variable>\" = success"
        )
    };
    assert_eq!(unheld(workflow), [unneeded, untested("docs")]);
    let listed = workflow.replace("needs:\n      - build\n", "needs: [build, docs]  # both\n");
    assert_eq!(unheld(&listed), [untested("docs")]);
    let single = workflow.replace("needs:\n      - build\n", "needs: build\n");
    assert_eq!(unheld(&single).len(), 2);
}

#[test]
fn a_gates_step_that_tests_nothing_or_forgives_a_failure_is_named() {
    let workflow = &yaml(&[
        "jobs:",
        "  gate:",
        "    steps:",
        "      - run: cargo xtask gate",
        "  gates:",
        "    needs: [gate]",
        "    steps:",
        "      - env:",
        "          GATE: ${{ needs.gate.result }}",
        "          OTHER: ${{ github.ref }}",
        "        run: test \"$GATE\" = success",
    ]);
    assert_eq!(unheld(workflow), Vec::<String>::new());
    let idle = |part: &str| {
        format!(
            "{WORKFLOW}: gates runs {part}, which holds no job to success: run only test \"$<variable>\" = success \
             for each job, joined by &&"
        )
    };
    let untested = format!(
        "{WORKFLOW}: gates passes whatever gate answers: give its step a variable of needs.gate.result and run test \
         \"$<variable>\" = success"
    );
    let echoed = workflow.replace("test \"$GATE\" = success", "echo \"gate $GATE\"");
    assert_eq!(unheld(&echoed), [untested.clone(), idle("echo \"gate $GATE\"")]);
    let forgiving = workflow.replace("= success\n", "= success || true\n");
    assert_eq!(unheld(&forgiving), [untested, idle("test \"$GATE\" = success || true")]);
    let chained = workflow.replace("= success\n", "= success && exit 0\n");
    assert_eq!(unheld(&chained), [idle("exit 0")]);
}

#[test]
fn a_gate_that_ci_skips_or_never_runs_is_named() {
    let workflow = "jobs:\n  gate:\n    steps:\n      - run: cargo xtask gate\n";
    assert_eq!(ungated(workflow), Vec::<String>::new());
    assert_eq!(
        ungated(&workflow.replace("      - run:", "      - if: false\n        run:")),
        [format!(
            "{WORKFLOW}: gate runs only on a condition, so the gate may be skipped: remove its if:"
        )]
    );
    for skipping in ["cargo xtask gate || true", "cargo xtask lint"] {
        assert_eq!(
            ungated(&workflow.replace(GATED, skipping)),
            [format!(
                "{WORKFLOW}: no job runs cargo xtask gate, so a pull request merges unchecked: add the step run: \
                 cargo xtask gate"
            )]
        );
    }
}

#[test]
fn a_workflow_that_loosens_the_gate_is_named() {
    let workflow = yaml(&[
        "jobs:",
        "  gate:",
        "    continue-on-error: true",
        "    env:",
        "      RUSTFLAGS: --cap-lints=warn  # CARGO_ALIAS_XTASK",
        "    steps:",
        "      - run: cargo xtask gate",
    ]);
    assert_eq!(
        loosened("ci.yml", &workflow),
        [
            "ci.yml: continue-on-error lets a job pass while it fails: remove it",
            "ci.yml: RUSTFLAGS can loosen the lint table or the tested build in CI: remove it"
        ]
    );
}

#[test]
fn an_action_named_by_a_tag_or_without_its_tag_is_named() {
    let sha = "3d3c42e5aac5ba805825da76410c181273ba90b1";
    let workflow = format!(
        "steps:\n  - uses: actions/checkout@{sha}  # v7.0.1\n  - uses: ./.github/actions/local\n  \
         - uses: actions/checkout@v4\n  - uses: actions/checkout@{sha}\n  - uses: docker://alpine:3  # 3\n  \
         - name: one\n    uses: Swatinem/rust-cache@d1527c8f  # v2\n"
    );
    let problem = |action: &str| {
        format!(
            "ci.yml: {action} is no full commit SHA with its tag as a comment, so it can move: write uses: \
             <action>@<40-character SHA>  # <tag>"
        )
    };
    assert_eq!(
        unpinned("ci.yml", &workflow),
        [
            problem("actions/checkout@v4"),
            problem(&format!("actions/checkout@{sha}")),
            problem("docker://alpine:3"),
            problem("Swatinem/rust-cache@d1527c8f"),
        ]
    );
}
