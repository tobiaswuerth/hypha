use std::fs;
use std::path::{Path, PathBuf};

use hypha_domain::answers::Failure;

use crate::arrangements::homeless;
use crate::files::put;
use crate::ledger::storage;

pub fn known(registry: &Path) -> Result<Vec<PathBuf>, Failure> {
    if !registry.try_exists().map_err(storage(registry))? {
        return Ok(Vec::new());
    }
    let listed = fs::read_to_string(registry).map_err(storage(registry))?;
    Ok(listed
        .lines()
        .filter(|line| !line.trim().is_empty())
        .map(PathBuf::from)
        .collect())
}

pub fn enlist(registry: &Path, project: &Path) -> Result<Vec<PathBuf>, Failure> {
    if registry.as_os_str().is_empty() {
        return Err(homeless("the projects hypha serve lists"));
    }
    let mut projects = known(registry)?;
    if !projects.iter().any(|listed| same(listed, project)) {
        projects.push(project.to_path_buf());
        keep(registry, &projects)?;
    }
    Ok(projects)
}

fn same(listed: &Path, project: &Path) -> bool {
    listed == project
        || fs::canonicalize(listed).is_ok_and(|real| fs::canonicalize(project).is_ok_and(|other| real == other))
}

pub fn delist(registry: &Path, project: &Path) -> Result<Vec<PathBuf>, Failure> {
    let mut projects = known(registry)?;
    let before = projects.len();
    projects.retain(|listed| listed != project);
    if projects.len() < before {
        keep(registry, &projects)?;
    }
    Ok(projects)
}

fn keep(registry: &Path, projects: &[PathBuf]) -> Result<(), Failure> {
    if let Some(folder) = registry.parent() {
        fs::create_dir_all(folder).map_err(storage(folder))?;
    }
    let lines: Vec<String> = projects
        .iter()
        .map(|project| project.display().to_string() + "\n")
        .collect();
    put(registry, &lines.concat())
}
