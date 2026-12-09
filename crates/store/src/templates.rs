use std::fmt::Display;
use std::fs;
use std::path::Path;

use hypha_domain::answers::{Code, Failure};
use hypha_domain::templates::FILE;

pub const DEFAULT_TEMPLATES: &str = include_str!("templates.txt");

fn unreadable<E: Display>(path: &Path) -> impl Fn(E) -> Failure + '_ {
    move |error| {
        let message = format!(
            "{}: {FILE} must be a readable UTF-8 text file ({error}): make it one, or delete it",
            path.display()
        );
        Failure::new(Code::Storage, message)
    }
}

pub fn templates_file(registry: &Path) -> Result<String, Failure> {
    let path = registry.with_file_name(FILE);
    if registry.as_os_str().is_empty() || !path.exists() {
        return Ok(String::new());
    }
    fs::read_to_string(&path).map_err(unreadable(&path))
}
