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
    while let Some(&character) = characters.get(at) {
        let rest = &characters[at..];
        let commented = comment(rest);
        if commented.is_some() {
            scanned.comments.push(scanned.code.matches('\n').count() + 1);
        }
        if let Some(length) = commented.or_else(|| literal(rest)) {
            scanned
                .code
                .extend(rest[..length].iter().filter(|&&skipped| skipped == '\n'));
            at += length;
        } else {
            scanned.code.push(character);
            at += 1;
        }
    }
    scanned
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
    while at < rest.len() {
        match rest[at..] {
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
    while at < rest.len() {
        match rest[at] {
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
