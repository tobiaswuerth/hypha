use std::path::Path;

use hypha_domain::answers::Failure;
use hypha_domain::templates::{Template, templates};
use hypha_store::templates_file;

pub fn offered(registry: &Path) -> Result<Vec<Template>, Failure> {
    templates(&templates_file(registry)?)
}
