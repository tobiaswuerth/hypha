use std::error::Error;
use std::fs;

use hypha_app::{Template, offered};
use hypha_domain::answers::Code;
use hypha_domain::templates::FILE;
use hypha_testkit::fresh;

#[test]
fn the_built_in_templates_are_offered_beside_the_users_file() -> Result<(), Box<dyn Error>> {
    let home = fresh!("offered")?;
    let registry = home.join("projects");
    let first = offered(&registry)?;
    assert_eq!(first.len(), 10);
    assert!(first.iter().all(|each| each.command.contains("{brief}")));
    assert!(!home.join(FILE).exists());
    let taken = first.first().ok_or("no built-in template")?.name.clone();
    let text = format!(
        "[mine]
agent {{brief}}

[{taken}]
replaced {{brief}}
"
    );
    fs::write(home.join(FILE), &text)?;
    let merged = offered(&registry)?;
    assert_eq!(merged.len(), 11);
    assert_eq!(
        merged.iter().take(2).cloned().collect::<Vec<Template>>(),
        [
            Template {
                name: "mine".to_owned(),
                command: "agent {brief}".to_owned()
            },
            Template {
                name: taken.clone(),
                command: "replaced {brief}".to_owned()
            }
        ]
    );
    assert_eq!(merged.iter().filter(|each| each.name == taken).count(), 1);
    assert_eq!(merged.last(), first.last());
    assert_eq!(fs::read_to_string(home.join(FILE))?, text);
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
