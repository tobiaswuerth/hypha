pub const TAG: char = '@';
pub const TAGS: [&str; 15] = [
    "param",
    "property",
    "type",
    "typedef",
    "returns",
    "template",
    "override",
    "satisfies",
    "callback",
    "import",
    "this",
    "enum",
    "extends",
    "implements",
    "overload",
];
pub const OPENS_A_PATTERN: [char; 18] = [
    ',', '=', ':', '[', '!', '&', '|', '?', ';', '+', '-', '*', '%', '<', '>', '~', '^', '\n',
];
pub const BEFORE_A_PATTERN: [&str; 14] = [
    "return",
    "typeof",
    "case",
    "do",
    "else",
    "in",
    "of",
    "new",
    "delete",
    "void",
    "throw",
    "yield",
    "await",
    "instanceof",
];
pub const HEADS: [&str; 4] = ["if", "while", "for", "with"];
pub const BLOCK_END: [char; 2] = ['*', '/'];
const LINE_END: [char; 1] = ['\n'];

#[must_use]
pub fn closed(rest: &[char], from: usize, end: &[char]) -> usize {
    rest.get(from..)
        .and_then(|tail| tail.windows(end.len()).position(|window| window == end))
        .map_or(rest.len(), |found| from + found + end.len())
}

#[must_use]
pub fn quoted(rest: &[char], quote: char) -> usize {
    let mut at = 1;
    while let Some(&character) = rest.get(at) {
        match character {
            '\\' if rest.get(at + 1..at + 3) == Some(&['\r', '\n'][..]) => at += 3,
            '\\' => at += 2,
            '\n' => return at,
            same if same == quote => return at + 1,
            _ => at += 1,
        }
    }
    rest.len()
}

#[derive(Debug, Default)]
struct Reading {
    pattern_next: bool,
    heads: Vec<bool>,
    braces: usize,
    dotted: bool,
    headed: bool,
}

impl Reading {
    fn after(&mut self, opens: bool) {
        self.pattern_next = opens;
        self.dotted = false;
        self.headed = false;
    }
}

#[must_use]
pub fn scripted(text: &[char]) -> Vec<usize> {
    let mut found = Vec::new();
    code(text, 0, false, &mut found);
    found
}

fn code(text: &[char], start: usize, nested: bool, found: &mut Vec<usize>) -> usize {
    let mut reading = Reading {
        pattern_next: true,
        ..Reading::default()
    };
    let mut at = start;
    while let Some(&character) = text.get(at) {
        if nested && character == '}' && reading.braces == 0 {
            return at + 1;
        }
        at = token(text, at, &mut reading, found);
    }
    text.len()
}

fn token(text: &[char], at: usize, reading: &mut Reading, found: &mut Vec<usize>) -> usize {
    let rest = text.get(at..).unwrap_or_default();
    let character = rest.first().copied().unwrap_or_default();
    match rest {
        ['/', '/', ..] => {
            found.push(at);
            reading.after(true);
            at + closed(rest, 0, &LINE_END)
        }
        ['/', '*', ..] => {
            let length = closed(rest, 2, &BLOCK_END);
            if !tagged(rest.get(..length).unwrap_or_default()) {
                found.push(at);
            }
            at + length
        }
        ['/', ..] if reading.pattern_next => {
            reading.after(false);
            at + pattern(rest)
        }
        ['"' | '\'', ..] => {
            reading.after(false);
            at + quoted(rest, character)
        }
        ['`', ..] => {
            reading.after(false);
            template(text, at, found)
        }
        ['+', '+', ..] | ['-', '-', ..] => at + 2,
        _ if character != '\n' && character.is_whitespace() => at + 1,
        _ if worded(character) => at + word(rest, reading),
        _ => {
            punctuation(character, reading);
            at + 1
        }
    }
}

fn word(rest: &[char], reading: &mut Reading) -> usize {
    let word: String = rest.iter().take_while(|&&each| worded(each)).collect();
    let property = reading.dotted;
    reading.after(!property && BEFORE_A_PATTERN.contains(&word.as_str()));
    reading.headed = !property && HEADS.contains(&word.as_str());
    word.chars().count()
}

fn punctuation(character: char, reading: &mut Reading) {
    match character {
        '(' => {
            reading.heads.push(reading.headed);
            reading.after(true);
        }
        ')' => {
            let head = reading.heads.pop().unwrap_or_default();
            reading.after(head);
        }
        '{' | '}' => {
            reading.braces = if character == '{' {
                reading.braces + 1
            } else {
                reading.braces.saturating_sub(1)
            };
            reading.after(true);
        }
        '.' => {
            reading.after(false);
            reading.dotted = true;
        }
        _ => reading.after(OPENS_A_PATTERN.contains(&character)),
    }
}

fn worded(character: char) -> bool {
    character.is_alphanumeric() || character == '_' || character == '$'
}

fn template(text: &[char], start: usize, found: &mut Vec<usize>) -> usize {
    let mut at = start + 1;
    while let Some(rest @ [_, ..]) = text.get(at..) {
        at = match rest {
            ['\\', ..] => at + 2,
            ['`', ..] => return at + 1,
            ['$', '{', ..] => code(text, at + 2, true, found),
            _ => at + 1,
        };
    }
    text.len()
}

fn pattern(rest: &[char]) -> usize {
    let mut at = 1;
    let mut class = false;
    while let Some(&character) = rest.get(at) {
        match character {
            '\\' => at += 2,
            '\n' => return at,
            '/' if !class => return at + 1,
            '[' | ']' => {
                class = character == '[';
                at += 1;
            }
            _ => at += 1,
        }
    }
    rest.len()
}

fn tagged(block: &[char]) -> bool {
    let block: String = block.iter().collect();
    let Some(inner) = block.strip_prefix("/**").and_then(|inner| inner.strip_suffix("*/")) else {
        return false;
    };
    let joined: Vec<char> = inner
        .lines()
        .map(|line| line.trim().trim_start_matches('*'))
        .collect::<Vec<&str>>()
        .join(" ")
        .chars()
        .collect();
    let mut at = skipped(&joined, 0);
    let mut items = 0;
    while at < joined.len() {
        let Some(next) = item(&joined, at) else {
            return false;
        };
        at = next;
        items += 1;
    }
    items > 0
}

fn skipped(text: &[char], from: usize) -> usize {
    from + text
        .get(from..)
        .unwrap_or_default()
        .iter()
        .take_while(|each| each.is_whitespace())
        .count()
}

fn item(text: &[char], start: usize) -> Option<usize> {
    if text.get(start) != Some(&TAG) {
        return None;
    }
    let name: String = text
        .get(start + 1..)?
        .iter()
        .take_while(|each| each.is_ascii_alphabetic())
        .collect();
    if !TAGS.contains(&name.as_str()) {
        return None;
    }
    let mut at = skipped(text, start + 1 + name.len());
    if text.get(at) == Some(&'{') {
        at = skipped(text, braced(text, at)?);
    }
    if text.get(at).is_some_and(|&next| next != TAG) {
        let named = text.get(at..)?.iter().take_while(|each| !each.is_whitespace()).count();
        at = skipped(text, at + named);
    }
    text.get(at).is_none_or(|&next| next == TAG).then_some(at)
}

fn braced(text: &[char], start: usize) -> Option<usize> {
    let mut depth = 0_usize;
    for (at, &character) in text.iter().enumerate().skip(start) {
        match character {
            '{' => depth += 1,
            '}' if depth == 1 => return Some(at + 1),
            '}' => depth = depth.saturating_sub(1),
            _ => {}
        }
    }
    None
}
