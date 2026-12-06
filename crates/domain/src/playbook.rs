use crate::answers::{Code, Failure};
use crate::drive::{
    AGENTS, CHECK_SECONDS, MODEL, MOST_AGENTS, MOST_CHECK_SECONDS, MOST_NAME_CHARS, MOST_RUNS, RUNS, plain_name,
};
use crate::policy::{Key, assignment, retired};
use crate::profiles::{Profile, RETIRED_ROLES, profile, role};

pub const EXTENSION: &str = "txt";
pub const POLICY: &str = "policy";
pub const DRIVE: &str = "drive";
pub const ROLE: &str = "role";
const COMMENT: char = '#';
const INDENT: &str = "  ";
const SEPARATOR: char = '=';
const HEADER: [&str; 3] = [
    "# A playbook: the setup of a project without its graph. Apply it with hypha playbook --apply <name>.",
    "# Lines of a role are the lines of its file under .hypha/roles, indented by two spaces.",
    "# A playbook changes only what it lists: what it leaves out stays as the project has it.",
];

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Playbook {
    pub policy: Vec<(Key, usize)>,
    pub agents: Option<usize>,
    pub runs: Option<usize>,
    pub check_seconds: Option<usize>,
    pub model: Option<String>,
    pub roles: Vec<(String, String)>,
    pub ignored: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Shelved {
    pub name: String,
    pub default: bool,
    pub book: Option<Playbook>,
    pub problem: String,
}

pub fn named(name: &str) -> Result<(), Failure> {
    if plain_name(name) {
        return Ok(());
    }
    Err(Failure::new(
        Code::Argument,
        format!("{name:?} cannot name a playbook: use 1 to {MOST_NAME_CHARS} letters, digits, - or _"),
    ))
}

#[derive(Debug)]
struct Body {
    profile: &'static Profile,
    line: usize,
    lines: Vec<String>,
}

#[derive(Debug)]
enum Section {
    Outside,
    Policy,
    Drive,
    Role(Body),
    Ignored,
}

struct Reader<'a> {
    file: &'a str,
    book: Playbook,
    open: Section,
    seen: Vec<String>,
}

impl Reader<'_> {
    fn refused(&self, line: usize, problem: &str, fix: &str) -> Failure {
        Failure::new(
            Code::Argument,
            format!("playbook {} line {line}: {problem}: {fix}", self.file),
        )
    }

    fn failed(&self, line: usize, failure: &Failure) -> Failure {
        Failure::new(
            failure.code,
            format!("playbook {} line {line}: {}", self.file, failure.message),
        )
    }

    fn line(&mut self, number: usize, raw: &str) -> Result<(), Failure> {
        let text = raw.trim();
        if text.is_empty() {
            if let Section::Role(body) = &mut self.open {
                body.lines.push(String::new());
            }
            return Ok(());
        }
        if let Some(content) = raw.strip_prefix(INDENT) {
            return self.indented(number, content);
        }
        if text.starts_with(COMMENT) {
            return Ok(());
        }
        if text.starts_with('[') {
            return self.header(number, text);
        }
        match self.open {
            Section::Policy => self.limit(number, text),
            Section::Drive => self.setting(number, text),
            Section::Role(_) | Section::Ignored => Err(self.refused(
                number,
                "a line of a role is not indented",
                "indent every line of a role's file by two spaces, or start a new [section]",
            )),
            Section::Outside => Err(self.refused(
                number,
                "a line stands before any section",
                "put a line like [policy], [drive] or [role work] above it",
            )),
        }
    }

    fn indented(&mut self, number: usize, content: &str) -> Result<(), Failure> {
        if let Section::Role(body) = &mut self.open {
            body.lines.push(content.to_owned());
            return Ok(());
        }
        if matches!(self.open, Section::Ignored) {
            return Ok(());
        }
        Err(self.refused(
            number,
            "an indented line stands outside a role",
            "indent only the lines of a [role <name>] section",
        ))
    }

    fn header(&mut self, number: usize, text: &str) -> Result<(), Failure> {
        let Some(inner) = text.strip_prefix('[').and_then(|rest| rest.strip_suffix(']')) else {
            return Err(self.refused(
                number,
                &format!("{text:?} has no closing bracket"),
                "write the section as [policy], [drive] or [role <name>]",
            ));
        };
        let inner = inner.trim();
        self.close()?;
        let section = inner
            .strip_prefix(ROLE)
            .filter(|rest| rest.starts_with(' '))
            .map(str::trim);
        let named = section.map_or_else(|| inner.to_owned(), |name| format!("{ROLE} {name}"));
        if self.seen.contains(&named) {
            return Err(self.refused(number, &format!("[{named}] is there twice"), "merge the two sections"));
        }
        self.open = match (inner, section) {
            (POLICY, _) => Section::Policy,
            (_, Some(name)) if RETIRED_ROLES.contains(&name) => {
                self.book.ignored.push(inner.to_owned());
                Section::Ignored
            }
            (DRIVE, _) => Section::Drive,
            (_, Some(name)) => {
                let profile = profile(name).map_err(|failure| self.failed(number, &failure))?;
                Section::Role(Body {
                    profile,
                    line: number,
                    lines: Vec::new(),
                })
            }
            _ => {
                return Err(self.refused(
                    number,
                    &format!("[{inner}] is no section"),
                    "write [policy], [drive] or [role <name>]",
                ));
            }
        };
        self.seen.push(named);
        Ok(())
    }

    fn limit(&mut self, number: usize, text: &str) -> Result<(), Failure> {
        let name = text.split_once(SEPARATOR).map_or(text, |(name, _)| name).trim();
        if retired(name) {
            if !self.book.ignored.iter().any(|ignored| ignored == name) {
                self.book.ignored.push(name.to_owned());
            }
            return Ok(());
        }
        let (key, value) = assignment(text).map_err(|failure| self.failed(number, &failure))?;
        if self.book.policy.iter().any(|(set, _)| *set == key) {
            let problem = format!("{} is there twice", key.limit().name);
            return Err(self.refused(number, &problem, "remove one of them"));
        }
        self.book.policy.push((key, value));
        Ok(())
    }

    fn setting(&mut self, number: usize, text: &str) -> Result<(), Failure> {
        let Some((name, value)) = text.split_once(SEPARATOR) else {
            return Err(self.refused(
                number,
                &format!("{text:?} sets nothing"),
                "write key = value, like agents = 2",
            ));
        };
        let (name, value) = (name.trim(), value.trim());
        let book = &self.book;
        let (taken, slot) = match name {
            AGENTS => (book.agents.is_some(), Some((1, MOST_AGENTS))),
            RUNS => (book.runs.is_some(), Some((1, MOST_RUNS))),
            CHECK_SECONDS => (book.check_seconds.is_some(), Some((1, MOST_CHECK_SECONDS))),
            MODEL => (book.model.is_some(), None),
            _ => {
                return Err(self.refused(
                    number,
                    &format!("{name:?} is no drive setting"),
                    "use agents, runs, check_seconds or model",
                ));
            }
        };
        if taken {
            return Err(self.refused(number, &format!("{name} is there twice"), "remove one of them"));
        }
        let Some((least, most)) = slot else {
            self.book.model = Some(value.to_owned());
            return Ok(());
        };
        let counted = value
            .parse::<usize>()
            .ok()
            .filter(|count| (least..=most).contains(count));
        let Some(count) = counted else {
            let problem = format!("{name} = {value} is not allowed");
            return Err(self.refused(
                number,
                &problem,
                &format!("write a whole number from {least} to {most}"),
            ));
        };
        match name {
            AGENTS => self.book.agents = Some(count),
            RUNS => self.book.runs = Some(count),
            _ => self.book.check_seconds = Some(count),
        }
        Ok(())
    }

    fn close(&mut self) -> Result<(), Failure> {
        let Section::Role(mut body) = core::mem::replace(&mut self.open, Section::Outside) else {
            return Ok(());
        };
        while body.lines.last().is_some_and(String::is_empty) {
            body.lines.pop();
        }
        if body.lines.is_empty() {
            return Err(self.refused(
                body.line,
                &format!("the role {} has no lines", body.profile.name),
                "indent the lines of its file by two spaces under the section",
            ));
        }
        let text = body.lines.join("\n") + "\n";
        role(body.profile, Some(&text)).map_err(|failure| self.failed(body.line, &failure))?;
        self.book.roles.push((body.profile.name.to_owned(), text));
        Ok(())
    }
}

pub fn parse(file: &str, text: &str) -> Result<Playbook, Failure> {
    let mut reader = Reader {
        file,
        book: Playbook::default(),
        open: Section::Outside,
        seen: Vec::new(),
    };
    for (index, raw) in text.lines().enumerate() {
        reader.line(index + 1, raw)?;
    }
    reader.close()?;
    Ok(reader.book)
}

fn drive_lines(book: &Playbook) -> Vec<String> {
    let numbers = [
        (AGENTS, book.agents),
        (RUNS, book.runs),
        (CHECK_SECONDS, book.check_seconds),
    ];
    let mut lines: Vec<String> = numbers
        .iter()
        .filter_map(|(name, value)| value.map(|value| format!("{name} = {value}")))
        .collect();
    lines.extend(
        book.model
            .iter()
            .map(|model| format!("{MODEL} = {model}").trim_end().to_owned()),
    );
    lines
}

fn section(label: &str, lines: &[String]) -> String {
    if lines.is_empty() {
        return String::new();
    }
    format!("\n[{label}]\n{}\n", lines.join("\n"))
}

#[must_use]
pub fn written(book: &Playbook) -> String {
    let limits: Vec<String> = book
        .policy
        .iter()
        .map(|(key, value)| format!("{} = {value}", key.limit().name))
        .collect();
    let mut text = HEADER.join("\n") + "\n" + &section(POLICY, &limits) + &section(DRIVE, &drive_lines(book));
    for (name, file) in &book.roles {
        let lines: Vec<String> = file
            .lines()
            .map(|line| {
                if line.is_empty() {
                    String::new()
                } else {
                    format!("{INDENT}{line}")
                }
            })
            .collect();
        text.push_str(&section(&format!("{ROLE} {name}"), &lines));
    }
    text
}

#[must_use]
pub fn describe(book: &Playbook) -> String {
    let mut parts = vec![format!("{} limits", book.policy.len())];
    let drive = drive_lines(book);
    if !drive.is_empty() {
        parts.push(format!("drive {}", drive.join(", ")));
    }
    if !book.roles.is_empty() {
        let names: Vec<&str> = book.roles.iter().map(|(name, _)| name.as_str()).collect();
        parts.push(format!("roles {}", names.join(", ")));
    }
    if !book.ignored.is_empty() {
        parts.push(format!(
            "ignored {}, which Hypha does not have any more",
            book.ignored.join(", ")
        ));
    }
    parts.join(", ")
}
