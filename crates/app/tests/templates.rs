use std::error::Error;
use std::fs;

use hypha_app::{Template, offered};
use hypha_domain::answers::Code;
use hypha_domain::templates::FILE;
use hypha_testkit::fresh;

#[test]
fn the_templates_come_from_the_file_beside_the_registry() -> Result<(), Box<dyn Error>> {
    let home = fresh!("offered")?;
    let registry = home.join("projects");
    let first = offered(&registry)?;
    assert_eq!(first.len(), 4);
    assert!(first.iter().all(|each| each.command.contains("{brief}")));
    fs::write(home.join(FILE), "[mine]\nagent {brief}\n")?;
    assert_eq!(
        offered(&registry)?,
        [Template {
            name: "mine".to_owned(),
            command: "agent {brief}".to_owned()
        }]
    );
    Ok(())
}

#[test]
fn a_malformed_file_is_refused_and_left_as_it_is() -> Result<(), Box<dyn Error>> {
    let home = fresh!("offered-malformed")?;
    fs::write(home.join(FILE), "agent {brief}\n")?;
    let refused = offered(&home.join("projects")).err().ok_or("accepted")?;
    assert_eq!(refused.code, Code::Argument);
    assert_eq!(fs::read_to_string(home.join(FILE))?, "agent {brief}\n");
    Ok(())
}
