use crate::answers::{Code, Failure};
use crate::drive::{MOST_NAME_CHARS, plain_name};

pub const FILE: &str = "templates.txt";
const COMMENT: char = '#';
const OPEN: char = '[';
const CLOSE: char = ']';

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Template {
    pub name: String,
    pub command: String,
}

struct Entry {
    line: usize,
    name: String,
    words: Vec<String>,
}

fn refused(line: usize, problem: &str, fix: &str) -> Failure {
    Failure::new(Code::Argument, format!("{FILE} line {line}: {problem}: {fix}"))
}

fn header(name: &str, line: usize, before: &[Entry]) -> Result<Entry, Failure> {
    let name = name.trim();
    if name.is_empty() {
        return Err(refused(
            line,
            "[] names no template",
            "write a name between the brackets, like [mine]",
        ));
    }
    if !plain_name(name) {
        let problem = format!("{name:?} cannot name a template");
        let fix = format!("use 1 to {MOST_NAME_CHARS} letters, digits, - or _");
        return Err(refused(line, &problem, &fix));
    }
    if before.iter().any(|entry| entry.name == name) {
        return Err(refused(
            line,
            &format!("[{name}] is there twice"),
            "rename or remove one",
        ));
    }
    Ok(Entry {
        line,
        name: name.to_owned(),
        words: Vec::new(),
    })
}

fn complete(entry: Entry) -> Result<Template, Failure> {
    if entry.words.is_empty() {
        let problem = format!("[{}] has no command", entry.name);
        return Err(refused(
            entry.line,
            &problem,
            "write the command under it, or remove the line",
        ));
    }
    Ok(Template {
        name: entry.name,
        command: entry.words.join(" "),
    })
}

fn lone_cr(text: &str) -> bool {
    text.replace("\r\n", "").contains('\r')
}

fn command_line(entries: &mut [Entry], content: &str, line: usize) -> Result<(), Failure> {
    if content.starts_with(OPEN) {
        let problem = format!("{content:?} is no [name] line");
        return Err(refused(
            line,
            &problem,
            "close the bracket and write nothing after it, like [mine]",
        ));
    }
    if content.chars().any(|each| each.is_control() && each != '\t') {
        return Err(refused(line, "the command has a control character", "remove it"));
    }
    let entry = entries.last_mut().ok_or_else(|| {
        refused(
            line,
            "a command stands before any [name]",
            "put a line like [mine] above it",
        )
    })?;
    entry.words.push(content.to_owned());
    Ok(())
}

pub fn templates(text: &str) -> Result<Vec<Template>, Failure> {
    if lone_cr(text) {
        let message = format!("{FILE} has line ends of a lone CR: save it with LF or CRLF line ends");
        return Err(Failure::new(Code::Argument, message));
    }
    let mut entries: Vec<Entry> = Vec::new();
    for (index, raw) in text.strip_prefix('\u{feff}').unwrap_or(text).lines().enumerate() {
        let line = index + 1;
        let content = raw.trim();
        if content.is_empty() || content.starts_with(COMMENT) {
            continue;
        }
        let named = content.strip_prefix(OPEN).and_then(|rest| rest.strip_suffix(CLOSE));
        if let Some(name) = named {
            let entry = header(name, line, &entries)?;
            entries.push(entry);
        } else {
            command_line(&mut entries, content, line)?;
        }
    }
    entries.into_iter().map(complete).collect()
}

#[must_use]
pub fn merged(user: &[Template], built_in: &[Template]) -> Vec<Template> {
    let kept = built_in
        .iter()
        .filter(|each| user.iter().all(|mine| mine.name != each.name));
    user.iter().chain(kept).cloned().collect()
}
