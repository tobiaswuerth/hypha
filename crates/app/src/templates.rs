use std::path::Path;

use hypha_domain::answers::Failure;
use hypha_domain::templates::{Template, merged, templates};
use hypha_store::{DEFAULT_TEMPLATES, templates_file};

pub fn offered(registry: &Path) -> Result<Vec<Template>, Failure> {
    let user = templates(&templates_file(registry)?)?;
    Ok(merged(&user, &templates(DEFAULT_TEMPLATES)?))
}
