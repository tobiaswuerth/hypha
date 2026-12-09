use std::fs;
use std::path::Path;

use hypha_domain::answers::Failure;
use hypha_domain::templates::FILE;

use crate::ledger::storage;

pub const DEFAULT_TEMPLATES: &str = include_str!("templates.txt");

pub fn templates_file(registry: &Path) -> Result<String, Failure> {
    let path = registry.with_file_name(FILE);
    if !path.exists() {
        return Ok(String::new());
    }
    fs::read_to_string(&path).map_err(storage(&path))
}
