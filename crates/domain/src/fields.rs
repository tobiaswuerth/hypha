use core::fmt::{self, Display, Formatter};

use crate::answers::{Code, Failure};
use crate::drive::{MOST_NAME_CHARS, plain_name};
use crate::kinds::Kind;
use crate::statuses::Status;
use crate::values::{EVERYONE, Node};

pub const MOST_TITLE_CHARS: usize = 120;
pub const MOST_CRITERION_CHARS: usize = 240;
pub const MOST_BODY_CHARS: usize = 1_200;
pub const MOST_NOTE_CHARS: usize = 500;
pub const JOINERS: [&str; 4] = [" and ", " & ", " + ", "; "];
pub const HIGHEST_PRIORITY: i64 = 1;
pub const DEFAULT_PRIORITY: i64 = 2;
pub const LOWEST_PRIORITY: i64 = 3;
pub const BREAKS: [char; 7] = ['\n', '\u{b}', '\u{c}', '\r', '\u{85}', '\u{2028}', '\u{2029}'];
const DIRECTIONS: [(char, char); 2] = [('\u{202a}', '\u{202e}'), ('\u{2066}', '\u{2069}')];

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Field {
    Title,
    Body,
    Criterion,
    Area,
    Tags,
    Refs,
    Priority,
    Recipient,
}

pub const FIELDS: [Field; 8] = [
    Field::Title,
    Field::Body,
    Field::Criterion,
    Field::Area,
    Field::Tags,
    Field::Refs,
    Field::Priority,
    Field::Recipient,
];

impl Field {
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Title => "title",
            Self::Body => "body",
            Self::Criterion => "criterion",
            Self::Area => "area",
            Self::Tags => "tags",
            Self::Refs => "refs",
            Self::Priority => "priority",
            Self::Recipient => "to",
        }
    }

    #[must_use]
    pub const fn content(self) -> bool {
        matches!(self, Self::Title | Self::Body | Self::Criterion)
    }
}

impl Display for Field {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.name())
    }
}

fn hidden(character: char) -> bool {
    (character.is_control() && character != '\n' && character != '\t')
        || DIRECTIONS
            .iter()
            .any(|(first, last)| (*first..=*last).contains(&character))
}

pub fn plain(name: &str, text: &str) -> Result<String, Failure> {
    let lines = text.replace("\r\n", "\n");
    match lines.chars().find(|character| hidden(*character)) {
        None => Ok(lines),
        Some(found) => Err(argument(format!(
            "--{name} holds the control character U+{:04X}: write it without control characters",
            u32::from(found)
        ))),
    }
}

#[must_use]
pub fn worded(text: &str) -> bool {
    text.chars().any(char::is_alphanumeric)
}

pub fn title(text: &str) -> Result<String, Failure> {
    let title = text.trim();
    if title.contains(BREAKS) {
        return Err(argument("a title is one line: put the rest in --body".to_owned()));
    }
    if !worded(title) {
        return Err(argument(
            "a title needs a word: say in one line what the node holds".to_owned(),
        ));
    }
    let length = title.chars().count();
    if length > MOST_TITLE_CHARS {
        return Err(argument(format!(
            "the title has {length} characters, more than {MOST_TITLE_CHARS}: shorten it and put the rest in --body"
        )));
    }
    Ok(title.to_owned())
}

pub fn body(text: &str) -> Result<String, Failure> {
    let body = text.trim();
    let length = body.chars().count();
    if length > MOST_BODY_CHARS {
        return Err(argument(format!(
            "the body has {length} characters, more than {MOST_BODY_CHARS}: keep its gist here and put the rest in a \
             file you name with --refs"
        )));
    }
    Ok(body.to_owned())
}

pub fn note(name: &str, text: &str) -> Result<String, Failure> {
    let note = text.trim();
    let length = note.chars().count();
    if length > MOST_NOTE_CHARS {
        return Err(argument(format!(
            "--{name} has {length} characters, more than {MOST_NOTE_CHARS}: say it in a few lines, and leave the rest \
             to a finding or a file"
        )));
    }
    Ok(note.to_owned())
}

pub fn criterion(kind: Kind, text: &str) -> Result<String, Failure> {
    let criterion = text.trim();
    let length = criterion.chars().count();
    let example = match kind {
        Kind::Goal => Some(("met", "a 10k-row import takes under 2 s")),
        Kind::Task => Some(("done", "the import test passes")),
        _ => None,
    };
    if let (0, Some((reached, like))) = (length, example) {
        return Err(argument(format!(
            "a {kind} needs --criterion: how anyone can tell it is {reached}, like \"{like}\""
        )));
    }
    if length > MOST_CRITERION_CHARS {
        return Err(argument(format!(
            "the criterion has {length} characters, more than {MOST_CRITERION_CHARS}: name the one check that tells, \
             and put the rest in --body"
        )));
    }
    Ok(criterion.to_owned())
}

#[must_use]
pub fn joined(title: &str) -> Option<&'static str> {
    let lowered = title.to_lowercase();
    JOINERS
        .into_iter()
        .find(|joiner| lowered.contains(joiner))
        .map(str::trim)
}

pub fn hint_text(text: &str) -> Result<(String, String), Failure> {
    let text = text.trim();
    let (first, rest) = text.split_once('\n').unwrap_or((text, ""));
    let first = first.trim();
    if first.chars().count() > MOST_TITLE_CHARS {
        let cut: String = first.chars().take(MOST_TITLE_CHARS).collect();
        return Ok((cut.trim_end().to_owned(), body(text)?));
    }
    Ok((title(first)?, body(rest)?))
}

pub fn recipient(name: &str, known: &[String]) -> Result<String, Failure> {
    let name = name.trim();
    let word = !name.is_empty() && !name.contains(char::is_whitespace);
    if word || known.iter().any(|each| each == name) {
        return Ok(name.to_owned());
    }
    Err(argument(format!(
        "\"{name}\" is no agent's name: send it to one of {}, or to an agent yet to call by its HYPHA_AGENT",
        known.join(", ")
    )))
}

#[must_use]
pub fn awaited(node: &Node, known: &[String]) -> Option<String> {
    let (id, name) = (node.id.as_str(), node.recipient.as_str());
    if name.is_empty() || known.iter().any(|each| each == name) {
        return None;
    }
    Some(format!(
        "{name} has not called yet: it gets {id} when it first calls, or hypha update {id} --to <name> sends it to \
         one of {}",
        known.join(", ")
    ))
}

pub fn caller(name: &str) -> Result<(), Failure> {
    if name == EVERYONE {
        return Err(argument(format!(
            "{EVERYONE} is reserved for hints to every agent: set HYPHA_AGENT to another name"
        )));
    }
    if plain_name(name) {
        return Ok(());
    }
    Err(argument(format!(
        "{name:?} cannot name an agent: set HYPHA_AGENT to 1 to {MOST_NAME_CHARS} letters, digits, - or _, like a, b2 \
         or review-bot"
    )))
}

pub fn acknowledging(hint: &Node, to: Status, actor: &str) -> Result<(), Failure> {
    if to != Status::Acknowledged || hint.recipient == actor {
        return Ok(());
    }
    let id = hint.id.as_str();
    let who = if hint.recipient == EVERYONE {
        "goes to every agent, and none acknowledges it".to_owned()
    } else {
        format!("goes to {0}, and only {0} acknowledges it", hint.recipient)
    };
    Err(refused(format!(
        "{id} {who}: to end it, hypha update {id} --status expired"
    )))
}

pub fn area(text: &str) -> Result<String, Failure> {
    let area = text
        .trim_matches(|character: char| character == '/' || character.is_whitespace())
        .to_lowercase();
    let sound = area
        .split('/')
        .all(|part| !part.is_empty() && !part.contains(char::is_whitespace));
    if area.is_empty() || sound {
        Ok(area)
    } else {
        Err(argument(format!(
            "area \"{text}\" is no path: write it like topic/subtopic, without spaces or empty parts"
        )))
    }
}

#[must_use]
pub fn within(area: &str, parent: &str) -> bool {
    !parent.is_empty() && (area == parent || area.strip_prefix(parent).is_some_and(|rest| rest.starts_with('/')))
}

pub fn tags(items: &[String]) -> Result<Vec<String>, Failure> {
    let mut kept: Vec<String> = Vec::new();
    for item in items {
        let tag = item.trim().to_lowercase();
        if tag.contains(char::is_whitespace) {
            return Err(argument(format!(
                "tag \"{tag}\" has a space: write each tag as one word, like {}",
                tag.split_whitespace().collect::<Vec<&str>>().join("-")
            )));
        }
        if !tag.is_empty() && !kept.contains(&tag) {
            kept.push(tag);
        }
    }
    Ok(kept)
}

pub fn refs(items: &[String]) -> Result<Vec<String>, Failure> {
    let mut kept: Vec<String> = Vec::new();
    for item in items {
        let reference = item.trim();
        if reference.contains(['\n', '\r']) {
            return Err(argument(
                "a ref is one line: pass each ref on its own, like --refs src/a.rs#L10-20".to_owned(),
            ));
        }
        if !reference.is_empty() && !kept.iter().any(|known| known == reference) {
            kept.push(reference.to_owned());
        }
    }
    Ok(kept)
}

pub fn priority(value: i64) -> Result<i64, Failure> {
    if (HIGHEST_PRIORITY..=LOWEST_PRIORITY).contains(&value) {
        Ok(value)
    } else {
        Err(argument(format!(
            "priority {value} is outside {HIGHEST_PRIORITY} to {LOWEST_PRIORITY}: \
             use {HIGHEST_PRIORITY} (high), {DEFAULT_PRIORITY} or {LOWEST_PRIORITY} (low)"
        )))
    }
}

pub fn changeable(node: &Node, field: Field) -> Result<(), Failure> {
    let (id, kind) = (node.id.as_str(), node.kind);
    if kind == Kind::Summary && field == Field::Area {
        return Err(refused(format!(
            "{id} is a summary, whose area is fixed: add a summary in the other area"
        )));
    }
    let criterion = field == Field::Criterion;
    let open = !field.content()
        || matches!(kind, Kind::Goal | Kind::Task | Kind::Question)
        || (kind == Kind::Hypothesis && criterion && node.criterion.is_empty());
    if open {
        return Ok(());
    }
    let message = match kind {
        Kind::Hypothesis if criterion => {
            format!("{id} has its criterion already, and it is set once: add a new hypothesis to test another way")
        }
        Kind::Hypothesis => {
            format!("{id} is a hypothesis, whose {field} stays: add a new hypothesis with --link relates:{id}")
        }
        Kind::Hint if node.status != Status::Expired => {
            format!("{id} is a hint, whose {field} stays: add a new hint and update {id} --status expired")
        }
        _ if !node.status.current() => format!(
            "{id} is {}, and the {field} of a {kind} stays: add a new {kind} instead",
            node.status
        ),
        _ => format!("{id} is a {kind}, whose {field} stays: add a new {kind} with --supersedes {id}"),
    };
    Err(refused(message))
}

fn argument(message: String) -> Failure {
    Failure::new(Code::Argument, message)
}

fn refused(message: String) -> Failure {
    Failure::new(Code::Refused, message)
}
