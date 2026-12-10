use crate::scripts::{BLOCK_END, closed, quoted, scripted};

pub const SCRIPTED: [&str; 8] = ["js", "mjs", "cjs", "jsx", "ts", "mts", "cts", "tsx"];
pub const STYLED: [&str; 1] = ["css"];
pub const MARKED: [&str; 4] = ["html", "htm", "svg", "xml"];
pub const RAW: [&str; 2] = ["textarea", "title"];
const MARKUP_START: [char; 4] = ['<', '!', '-', '-'];
const MARKUP_END: [char; 3] = ['-', '-', '>'];
const MARKUP_BANG_END: [char; 4] = ['-', '-', '!', '>'];
const CDATA_START: [char; 9] = ['<', '!', '[', 'C', 'D', 'A', 'T', 'A', '['];
const CDATA_END: [char; 3] = [']', ']', '>'];
const URL: &str = "url(";
const URL_END: [char; 1] = [')'];
type Remarker = fn(&[char]) -> Vec<usize>;

#[must_use]
pub fn remarks(path: &str, text: &str) -> Vec<usize> {
    let characters: Vec<char> = text.chars().collect();
    let kind = path.rsplit_once('.').map_or("", |(_, kind)| kind);
    let starts = if SCRIPTED.contains(&kind) {
        scripted(&characters)
    } else if STYLED.contains(&kind) {
        styled(&characters)
    } else if MARKED.contains(&kind) {
        marked(&characters)
    } else {
        Vec::new()
    };
    starts.into_iter().map(|at| line(&characters, at)).collect()
}

fn line(text: &[char], at: usize) -> usize {
    text.iter().take(at).filter(|&&character| character == '\n').count() + 1
}

fn styled(text: &[char]) -> Vec<usize> {
    let mut found = Vec::new();
    let mut at = 0;
    while let Some(rest @ &[character, ..]) = text.get(at..) {
        at += match rest {
            ['/', '*', ..] => {
                found.push(at);
                closed(rest, 2, &BLOCK_END)
            }
            ['"' | '\'', ..] => quoted(rest, character),
            _ if unquoted_url(rest) => closed(rest, URL.len(), &URL_END),
            _ => 1,
        };
    }
    found
}

fn unquoted_url(rest: &[char]) -> bool {
    let opening: String = rest.iter().take(URL.len()).collect();
    let first = rest
        .get(URL.len()..)
        .unwrap_or_default()
        .iter()
        .find(|each| !each.is_whitespace());
    opening.eq_ignore_ascii_case(URL) && first.is_some_and(|each| !matches!(each, '"' | '\''))
}

fn marked(text: &[char]) -> Vec<usize> {
    let mut found = Vec::new();
    let mut at = 0;
    while at < text.len() {
        at += markup(text, at, &mut found).max(1);
    }
    found
}

fn markup(text: &[char], at: usize, found: &mut Vec<usize>) -> usize {
    let rest = text.get(at..).unwrap_or_default();
    if rest.starts_with(&MARKUP_START) {
        found.push(at);
        return commented(rest);
    }
    if rest.starts_with(&CDATA_START) {
        return closed(rest, CDATA_START.len(), &CDATA_END);
    }
    let Some(name) = element(rest) else {
        return 1;
    };
    let tag = tag_length(rest);
    tag + inside(text, at + tag, &name, found)
}

fn commented(rest: &[char]) -> usize {
    match rest.get(MARKUP_START.len()..).unwrap_or_default() {
        ['>', ..] => MARKUP_START.len() + 1,
        ['-', '>', ..] => MARKUP_START.len() + 2,
        _ => closed(rest, MARKUP_START.len(), &MARKUP_END).min(closed(rest, MARKUP_START.len(), &MARKUP_BANG_END)),
    }
}

fn element(rest: &[char]) -> Option<String> {
    let [opening, first, ..] = rest else {
        return None;
    };
    (*opening == '<' && first.is_ascii_alphabetic()).then(|| {
        rest.iter()
            .skip(1)
            .take_while(|each| each.is_ascii_alphanumeric() || matches!(each, '-' | ':'))
            .collect::<String>()
            .to_ascii_lowercase()
    })
}

fn tag_length(rest: &[char]) -> usize {
    let mut at = 1;
    while let Some(&character) = rest.get(at) {
        match character {
            '"' | '\'' => at += closed(rest.get(at..).unwrap_or_default(), 1, &[character]),
            '>' => return at + 1,
            _ => at += 1,
        }
    }
    rest.len()
}

fn inside(text: &[char], start: usize, name: &str, found: &mut Vec<usize>) -> usize {
    let read: Option<Remarker> = match name {
        "script" => Some(scripted),
        "style" => Some(styled),
        raw if RAW.contains(&raw) => None,
        _ => return 0,
    };
    let end = closing(text, start, name);
    let body = text.get(start..end).unwrap_or_default();
    found.extend(
        read.map_or_else(Vec::new, |read| read(body))
            .into_iter()
            .map(|at| start + at),
    );
    end - start
}

fn closing(text: &[char], start: usize, name: &str) -> usize {
    let wanted: Vec<char> = format!("</{name}").chars().collect();
    text.get(start..)
        .and_then(|tail| {
            tail.windows(wanted.len()).position(|window| {
                window
                    .iter()
                    .zip(&wanted)
                    .all(|(one, other)| one.eq_ignore_ascii_case(other))
            })
        })
        .map_or(text.len(), |found| start + found)
}
