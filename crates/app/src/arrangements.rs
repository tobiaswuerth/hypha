use std::path::Path;

use hypha_domain::answers::Failure;
use hypha_store::{
    default_arrangement, drop_project_arrangement, find, keep_default_arrangement, keep_project_arrangement,
    project_arrangement,
};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Arranged {
    pub project: Option<String>,
    pub default: Option<String>,
}

pub fn arranged(directory: &Path, registry: &Path) -> Result<Arranged, Failure> {
    let site = find(directory)?;
    Ok(Arranged {
        project: project_arrangement(&site)?,
        default: default_arrangement(registry)?,
    })
}

pub fn arrange(directory: &Path, text: &str) -> Result<(), Failure> {
    keep_project_arrangement(&find(directory)?, text)
}

pub fn arrange_default(registry: &Path, text: &str) -> Result<(), Failure> {
    keep_default_arrangement(registry, text)
}

pub fn unarrange(directory: &Path) -> Result<(), Failure> {
    drop_project_arrangement(&find(directory)?)
}
