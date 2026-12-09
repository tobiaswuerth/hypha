use std::path::Path;

use hypha_domain::answers::{Code, Failure};
use hypha_store::{enlist, find};

pub fn enlist_here(registry: &Path, directory: &Path) -> Result<(), Failure> {
    match find(directory) {
        Ok(site) => enlist(registry, &site.project).map(drop),
        Err(failure) if failure.code == Code::Missing => Ok(()),
        Err(failure) => Err(failure),
    }
}
