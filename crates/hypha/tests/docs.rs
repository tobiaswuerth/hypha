use std::error::Error;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::str::Chars;

use hypha_app::{MCP, SERVE, VERBS, WORK};

const MANIFEST: &str = "Cargo.toml";
const MEMBERS: &str = "members = [";
const README: &str = "README.md";
const CHANGELOG: &str = "CHANGELOG.md";
const MARKDOWN: &str = ".md";
const RUST: &str = ".rs";
const CRATES: &str = "crates/";
const SHIPPED: &str = "src/";
const LOCAL: &str = "reports";
const CALLED: &str = "hypha ";
const JOINED: &str = "_-./\\";
const LINKED: &str = "](";
const SCHEMES: [&str; 3] = ["http://", "https://", "mailto:"];
const ADDITIONS: [&str; 2] = ["hypha add task \"", "hypha add goal \""];
const CRITERION: &str = "--criterion";
const PAGE: &str = "crates/web/page/";
const SCRIPT: &str = ".js";
const AGNOSTIC: &str = "crates/hypha/tests/docs.rs";
const DEFAULTS: &str = "crates/store/src/templates.txt";
const HARNESSES: &str = "anthropic chatgpt claude codex copilot gemini gpt haiku openai opus sonnet windsurf";
const ESCAPES: [&str; 3] = ["\\n", "\\r", "\\t"];

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn tracked(root: &Path) -> Result<Vec<String>, Box<dyn Error>> {
    let output = Command::new("git")
        .args(["ls-files", "-z"])
        .current_dir(root)
        .output()?;
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    let listed = String::from_utf8(output.stdout)?;
    Ok(listed
        .split('\0')
        .filter(|path| !path.is_empty())
        .map(str::to_owned)
        .collect())
}

fn members(manifest: &str) -> Vec<String> {
    let listed = manifest
        .split_once(MEMBERS)
        .and_then(|(_, rest)| rest.split_once(']'))
        .map_or("", |(list, _)| list);
    listed
        .split(',')
        .map(|member| member.trim().trim_matches('"'))
        .filter(|member| !member.is_empty())
        .map(str::to_owned)
        .collect()
}

fn shipped(path: &str) -> bool {
    let inner = path
        .strip_prefix(CRATES)
        .and_then(|rest| rest.split_once('/'))
        .map_or("", |(_, inner)| inner);
    inner.starts_with(SHIPPED) && path.ends_with(RUST)
}

fn prose(path: &str) -> bool {
    path.ends_with(MARKDOWN) && path != CHANGELOG
}

fn page(path: &str) -> bool {
    path.starts_with(PAGE) && path.ends_with(SCRIPT) && !path.contains("/tests/")
}

fn uncriterioned(path: &str, text: &str) -> Vec<String> {
    ADDITIONS
        .iter()
        .flat_map(|addition| text.match_indices(addition))
        .filter_map(|(at, _)| text.get(at..))
        .filter_map(|rest| rest.lines().next())
        .filter(|command| !command.contains(CRITERION))
        .map(|command| {
            format!("{path}: {command}: add {CRITERION} \"<how to tell>\", since hypha add refuses a goal or task without one")
        })
        .collect()
}

fn literals(code: &str) -> Vec<String> {
    let mut found = Vec::new();
    let mut open: Option<String> = None;
    let mut characters = code.chars();
    while let Some(character) = characters.next() {
        match (open.as_mut(), character) {
            (Some(text), '\\') => escaped(text, &mut characters),
            (Some(_), '"') => found.extend(open.take()),
            (Some(text), other) => text.push(other),
            (None, '"') => open = Some(String::new()),
            (None, '\'') => skip_character_literal(&mut characters),
            (None, 'r') => found.extend(raw(&mut characters)),
            (None, _) => {}
        }
    }
    found
}

fn escaped(text: &mut String, characters: &mut Chars<'_>) {
    match characters.next() {
        Some('\n') => {
            let rest = characters.as_str().trim_start();
            *characters = rest.chars();
        }
        other => text.extend(other),
    }
}

fn skip_character_literal(characters: &mut Chars<'_>) {
    let rest = characters.as_str();
    if rest.starts_with('\\') {
        characters.nth(1);
        characters.find(|character| *character == '\'');
    } else if rest.chars().nth(1) == Some('\'') {
        characters.nth(1);
    }
}

fn raw(characters: &mut Chars<'_>) -> Option<String> {
    let rest = characters.as_str();
    let hashes = rest.chars().take_while(|character| *character == '#').count();
    let text = rest.get(hashes..)?.strip_prefix('"')?;
    let end = format!("\"{}", "#".repeat(hashes));
    let (inside, after) = text.split_once(&end)?;
    *characters = after.chars();
    Some(inside.to_owned())
}

fn mentions(text: &str) -> Vec<String> {
    text.match_indices(CALLED)
        .filter(|(at, _)| {
            let before = text.get(..*at).and_then(|before| before.chars().next_back());
            before.is_none_or(|character| !character.is_alphanumeric() && !JOINED.contains(character))
        })
        .filter_map(|(at, _)| text.get(at + CALLED.len()..))
        .map(|rest| {
            rest.chars()
                .take_while(|character| character.is_ascii_lowercase() || *character == '-')
                .collect::<String>()
        })
        .filter(|word| word.starts_with(|character: char| character.is_ascii_lowercase()))
        .collect()
}

fn harness(word: &str) -> bool {
    let mut humps = String::new();
    let mut characters = word.chars().peekable();
    while let Some(character) = characters.next() {
        if character.is_ascii_uppercase() && characters.peek().is_some_and(char::is_ascii_lowercase) {
            humps.push(' ');
        }
        humps.push(character.to_ascii_lowercase());
    }
    let names: Vec<&str> = HARNESSES.split(' ').collect();
    names.contains(&word.to_ascii_lowercase().as_str()) || humps.split(' ').any(|hump| names.contains(&hump))
}

fn harnesses(path: &str, text: &str) -> Vec<String> {
    let mut named = Vec::new();
    for (number, line) in text.lines().enumerate() {
        let plain = ESCAPES
            .iter()
            .fold(line.to_owned(), |plain, escape| plain.replace(escape, " "));
        for word in plain.split(|character: char| !character.is_ascii_alphanumeric()) {
            if harness(word) {
                named.push(format!(
                    "{path}:{}: {word} names one agent harness or model: Hypha works with any, so describe the \
                     contract instead",
                    number + 1
                ));
            }
        }
    }
    named
}
fn links(text: &str) -> Vec<String> {
    text.split(LINKED)
        .skip(1)
        .filter_map(|rest| rest.split_once(')'))
        .filter_map(|(target, _)| target.split_whitespace().next())
        .map(|target| target.trim_start_matches('<').trim_end_matches('>'))
        .map(|target| target.split_once('#').map_or(target, |(file, _)| file))
        .filter(|target| !target.is_empty() && !SCHEMES.iter().any(|scheme| target.starts_with(scheme)))
        .map(str::to_owned)
        .collect()
}

fn resolve(folder: &str, target: &str) -> Option<String> {
    let mut parts: Vec<&str> = folder.split('/').filter(|part| !part.is_empty()).collect();
    for part in target.split('/') {
        match part {
            "" | "." => {}
            ".." => {
                parts.pop()?;
            }
            other => parts.push(other),
        }
    }
    Some(parts.join("/"))
}

fn judged(path: &str, target: &str, files: &[String]) -> Option<String> {
    let folder = path.rsplit_once('/').map_or("", |(folder, _)| folder);
    let start = if target.starts_with('/') { "" } else { folder };
    let Some(resolved) = resolve(start, target) else {
        return Some(format!(
            "{path}: the link to {target} leaves the repository: link a file in it"
        ));
    };
    if resolved == LOCAL || resolved.starts_with(&format!("{LOCAL}/")) {
        return Some(format!(
            "{path}: the link to {target} points into {LOCAL}/, which stays on one machine: link a tracked file, or \
             drop the link"
        ));
    }
    let inside = format!("{resolved}/");
    let leads = resolved.is_empty() || files.iter().any(|file| *file == resolved || file.starts_with(&inside));
    (!leads).then(|| {
        format!("{path}: the link to {target} leads to no tracked file: fix the path, or run git add {resolved}")
    })
}

#[test]
fn every_member_of_the_workspace_has_a_tracked_readme() -> Result<(), Box<dyn Error>> {
    let root = root();
    let files = tracked(&root)?;
    let members = members(&fs::read_to_string(root.join(MANIFEST))?);
    assert!(
        members.contains(&"crates/hypha".to_owned()),
        "read {members:?} from the line {MEMBERS} of {MANIFEST}: keep the members in that list"
    );
    let missing: Vec<String> = members
        .iter()
        .map(|member| format!("{member}/{README}"))
        .filter(|readme| !files.contains(readme))
        .collect();
    assert_eq!(missing, Vec::<String>::new(), "write these READMEs and git add them");
    Ok(())
}

#[test]
fn every_hypha_command_in_the_docs_and_the_messages_is_a_verb() -> Result<(), Box<dyn Error>> {
    let root = root();
    let known: Vec<&str> = VERBS.iter().map(|verb| verb.name).chain([MCP, SERVE, WORK]).collect();
    let names = known.join(", ");
    let mut unknown = Vec::new();
    for path in tracked(&root)?.into_iter().filter(|path| prose(path) || shipped(path)) {
        let text = fs::read_to_string(root.join(&path))?;
        let texts = if shipped(&path) { literals(&text) } else { vec![text] };
        let words = texts.iter().flat_map(|text| mentions(text));
        unknown.extend(
            words
                .filter(|word| !known.contains(&word.as_str()))
                .map(|word| format!("{path}: hypha {word} is no verb: name one of {names}, or add {word} to VERBS")),
        );
    }
    assert_eq!(unknown, Vec::<String>::new());
    Ok(())
}

#[test]
fn every_goal_or_task_the_docs_and_the_messages_suggest_names_its_criterion() -> Result<(), Box<dyn Error>> {
    let root = root();
    let mut lacking = Vec::new();
    for path in tracked(&root)?
        .into_iter()
        .filter(|path| prose(path) || shipped(path) || page(path))
    {
        let text = fs::read_to_string(root.join(&path))?;
        let texts = if shipped(&path) { literals(&text) } else { vec![text] };
        lacking.extend(texts.iter().flat_map(|text| uncriterioned(&path, text)));
    }
    assert_eq!(lacking, Vec::<String>::new());
    Ok(())
}

#[test]
fn a_suggested_goal_or_task_without_a_criterion_is_named() {
    let text = "run hypha add task \"Parse\" --parent g-1\nor hypha add goal \"Ship\" --criterion \"it ships\"\nhypha add \
                goal or question";
    assert_eq!(
        uncriterioned("a.md", text),
        [
            "a.md: hypha add task \"Parse\" --parent g-1: add --criterion \"<how to tell>\", since hypha add refuses a goal \
             or task without one"
        ]
    );
    assert!(
        page("crates/web/page/draw.js") && !page("crates/web/page/tests/fake.js") && !page("crates/web/page/style.css")
    );
}

#[test]
fn every_relative_link_in_the_docs_leads_to_a_tracked_file() -> Result<(), Box<dyn Error>> {
    let root = root();
    let files = tracked(&root)?;
    let mut broken = Vec::new();
    for path in files.iter().filter(|path| path.ends_with(MARKDOWN)) {
        let text = fs::read_to_string(root.join(path))?;
        broken.extend(links(&text).iter().filter_map(|target| judged(path, target, &files)));
    }
    assert_eq!(broken, Vec::<String>::new());
    Ok(())
}

#[test]
fn the_scan_reads_commands_in_string_literals_and_skips_code_and_flags() {
    let code = "fn told<'a>(name: &'a str) -> [&'a str; 4] {\n    let quote = '\"';\n    let tick = '\\'';\n    \
                [\"run hypha init \\\"now\\\"\", r#\"say \"hypha orient\"\"#, \"hypha \\\n        mcp\", \
                \"hypha --version\"]\n}\nhypha flag";
    let said: Vec<String> = literals(code).iter().flat_map(|text| mentions(text)).collect();
    assert_eq!(said, ["init", "orient", "mcp"]);
    let written = "Run `hypha init`, see crates/hypha mcp, .hypha init, Hypha is, subhypha orient, hypha Init.";
    assert_eq!(mentions(written), ["init"]);
}

#[test]
fn a_link_is_judged_by_where_it_leads() {
    let files = ["README.md".to_owned(), "crates/app/README.md".to_owned()];
    let targets = links("[a](crates/app/README.md#use) [b](https://x.org) [c](#top) [d](<crates/app/> \"t\")");
    assert_eq!(targets, ["crates/app/README.md", "crates/app/"]);
    assert_eq!(judged("crates/cli/README.md", "../app/README.md", &files), None);
    assert_eq!(judged("crates/cli/README.md", "/README.md", &files), None);
    assert_eq!(judged("crates/cli/README.md", "../..", &files), None);
    let judgements = [
        judged("README.md", "../outside.md", &files),
        judged("README.md", "reports/plan.md", &files),
        judged("README.md", "crates/gone.md", &files),
    ];
    assert_eq!(
        judgements,
        [
            Some("README.md: the link to ../outside.md leaves the repository: link a file in it".to_owned()),
            Some(
                "README.md: the link to reports/plan.md points into reports/, which stays on one machine: link a \
                 tracked file, or drop the link"
                    .to_owned()
            ),
            Some(
                "README.md: the link to crates/gone.md leads to no tracked file: fix the path, or run git add \
                 crates/gone.md"
                    .to_owned()
            ),
        ]
    );
}

#[test]
fn the_repository_names_no_agent_harness_or_model() -> Result<(), Box<dyn Error>> {
    let root = root();
    let mut named = Vec::new();
    for path in tracked(&root)?
        .into_iter()
        .filter(|path| path != AGNOSTIC && path != DEFAULTS)
    {
        if let Ok(text) = fs::read_to_string(root.join(&path)) {
            named.extend(harnesses(&path, &text));
        }
    }
    assert_eq!(named, Vec::<String>::new());
    Ok(())
}

#[test]
fn a_harness_or_a_model_is_named_wherever_it_stands() {
    let text = "Start it in Claude Code\nor .claude/settings.json beside CLAUDE.md\nmove the cursor, not GPT-4\n\
                run\\nclaude, \\tCodex, runClaude or OpenAI, not an octopus or MemGPT";
    let fix = "names one agent harness or model: Hypha works with any, so describe the contract instead";
    assert_eq!(
        harnesses("a.md", text),
        [
            format!("a.md:1: Claude {fix}"),
            format!("a.md:2: claude {fix}"),
            format!("a.md:2: CLAUDE {fix}"),
            format!("a.md:3: GPT {fix}"),
            format!("a.md:4: claude {fix}"),
            format!("a.md:4: Codex {fix}"),
            format!("a.md:4: runClaude {fix}"),
            format!("a.md:4: OpenAI {fix}"),
        ]
    );
}
