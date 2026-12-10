use std::iter::{once, repeat_n};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Scanned {
    pub code: String,
    pub comments: Vec<usize>,
}

#[must_use]
pub fn scan(text: &str) -> Scanned {
    let characters: Vec<char> = text.chars().collect();
    let mut scanned = Scanned {
        code: String::new(),
        comments: Vec::new(),
    };
    let mut at = 0;
    while let Some(rest @ &[character, ..]) = characters.get(at..) {
        let commented = comment(rest);
        if commented.is_some() {
            scanned.comments.push(scanned.code.matches('\n').count() + 1);
        }
        if let Some(length) = commented.or_else(|| literal(rest)) {
            scanned
                .code
                .extend(rest.iter().take(length).filter(|&&skipped| skipped == '\n'));
            at += length;
        } else {
            scanned.code.push(character);
            at += 1;
        }
    }
    scanned
}

pub fn numbered(text: &str) -> impl Iterator<Item = (usize, &str)> {
    text.lines().enumerate().map(|(index, line)| (index + 1, line))
}

pub fn words(line: &str) -> impl Iterator<Item = &str> {
    line.split(|character: char| !(character.is_alphanumeric() || character == '_'))
}

pub fn paths(line: &str) -> impl Iterator<Item = &str> {
    line.split(|character: char| !(character.is_alphanumeric() || character == '_' || character == ':'))
}

fn comment(rest: &[char]) -> Option<usize> {
    match rest {
        ['/', '/', ..] => Some(
            rest.iter()
                .position(|&character| character == '\n')
                .unwrap_or(rest.len()),
        ),
        ['/', '*', ..] => Some(block(rest)),
        _ => None,
    }
}

fn block(rest: &[char]) -> usize {
    let mut depth = 0_usize;
    let mut at = 0;
    while let Some(tail @ [_, ..]) = rest.get(at..) {
        match tail {
            ['/', '*', ..] => {
                depth += 1;
                at += 2;
            }
            ['*', '/', ..] if depth == 1 => return at + 2,
            ['*', '/', ..] => {
                depth -= 1;
                at += 2;
            }
            _ => at += 1,
        }
    }
    rest.len()
}

fn literal(rest: &[char]) -> Option<usize> {
    match rest {
        ['"', ..] => Some(quoted(rest)),
        ['r', '"' | '#', ..] => raw(rest),
        ['\'', '\\', ..] => Some(
            rest.iter()
                .skip(3)
                .position(|&character| character == '\'')
                .map_or(rest.len(), |end| end + 4),
        ),
        ['\'', _, '\'', ..] => Some(3),
        _ => None,
    }
}

fn quoted(rest: &[char]) -> usize {
    let mut at = 1;
    while let Some(&character) = rest.get(at) {
        match character {
            '\\' => at += 2,
            '"' => return at + 1,
            _ => at += 1,
        }
    }
    rest.len()
}

fn raw(rest: &[char]) -> Option<usize> {
    let hashes = rest.iter().skip(1).take_while(|&&character| character == '#').count();
    let opened = hashes + 2;
    if rest.get(hashes + 1) != Some(&'"') {
        return None;
    }
    let closing: Vec<char> = once('"').chain(repeat_n('#', hashes)).collect();
    let end = rest
        .get(opened..)?
        .windows(closing.len())
        .position(|window| window == closing);
    Some(end.map_or(rest.len(), |end| opened + end + closing.len()))
}

#[must_use]
pub fn attributes(code: &str) -> Vec<(usize, String)> {
    let characters: Vec<char> = code.chars().collect();
    let mut found = Vec::new();
    let mut line = 1;
    let mut at = 0;
    while let Some(rest @ [_, ..]) = characters.get(at..) {
        let opened = opening(rest);
        let length = opened.map_or(1, |bracket| bracket + closing(rest.get(bracket..).unwrap_or_default()));
        let span: String = rest.iter().take(length).collect();
        if opened.is_some() {
            found.push((line, span.clone()));
        }
        line += span.matches('\n').count();
        at += length;
    }
    found
}

fn closing(rest: &[char]) -> usize {
    let mut depth = 0_usize;
    for (at, character) in rest.iter().enumerate() {
        match character {
            '[' => depth += 1,
            ']' if depth == 1 => return at + 1,
            ']' => depth = depth.saturating_sub(1),
            _ => {}
        }
    }
    rest.len()
}

fn opening(rest: &[char]) -> Option<usize> {
    let (hash, tail) = rest.split_first()?;
    let spaced = |from: usize| {
        from + tail
            .get(from..)
            .unwrap_or_default()
            .iter()
            .take_while(|each| each.is_whitespace())
            .count()
    };
    let mut at = spaced(0);
    if tail.get(at) == Some(&'!') {
        at = spaced(at + 1);
    }
    (*hash == '#' && tail.get(at) == Some(&'[')).then_some(at + 1)
}
