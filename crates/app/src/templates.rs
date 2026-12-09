use std::path::Path;

use hypha_domain::answers::Failure;
use hypha_domain::templates::{Template, merged, templates};
use hypha_store::{DEFAULT_TEMPLATES, templates_file};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Offered {
    pub templates: Vec<Template>,
    pub problem: Option<String>,
}

fn users(registry: &Path) -> Result<Vec<Template>, Failure> {
    templates(&templates_file(registry)?)
}

pub fn offered(registry: &Path) -> Result<Offered, Failure> {
    let built_in = templates(DEFAULT_TEMPLATES)?;
    Ok(match users(registry) {
        Ok(user) => Offered {
            templates: merged(&user, &built_in),
            problem: None,
        },
        Err(failure) => Offered {
            templates: built_in,
            problem: Some(failure.message),
        },
    })
}
