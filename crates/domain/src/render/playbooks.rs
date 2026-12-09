use crate::playbook::{Playbook, Shelved, describe};
use crate::render::lists::{DOT, section};

pub const CHANGE: &str = "hypha playbook --export <name> saves this project's setup, --apply <name> applies one to it, \
                          --default <name> makes one the default that hypha init applies to a new project";
pub const NONE: &str = "none yet: hypha playbook --export <name> saves this project's setup as the first";

#[must_use]
pub fn listed(shelf: &[Shelved]) -> String {
    let lines: Vec<String> = shelf
        .iter()
        .map(|shelved| {
            let marker = if shelved.default { " (default)" } else { "" };
            let what = shelved
                .book
                .as_ref()
                .map_or_else(|| format!("broken: {}", shelved.problem), describe);
            format!("{}{marker}{DOT}{what}", shelved.name)
        })
        .collect();
    let lines = if lines.is_empty() { vec![NONE.to_owned()] } else { lines };
    section("PLAYBOOKS", &lines) + &section("CHANGE", &[CHANGE.to_owned()])
}

#[must_use]
pub fn exported(name: &str, book: &Playbook) -> String {
    format!("saved this project's setup as playbook {name}: {}\n", describe(book))
}

#[must_use]
pub fn applied(name: &str, book: &Playbook) -> String {
    format!("applied playbook {name}: {}\n", describe(book))
}

#[must_use]
pub fn initial(name: &str, book: &Playbook) -> String {
    format!("applied the default playbook {name}: {}\n", describe(book))
}

#[must_use]
pub fn unapplied(name: &str, problem: &str) -> String {
    format!("the default playbook {name} was not applied: {problem}: fix it, then run hypha playbook --apply {name}\n")
}

#[must_use]
pub fn unread(problem: &str) -> String {
    format!("the default playbook was not applied: {problem}: set it with hypha playbook --default <name>\n")
}

#[must_use]
pub fn defaulted(name: &str) -> String {
    format!("playbook {name} is now the default: hypha init applies it to a new project\n")
}
