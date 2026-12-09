use std::error::Error;
use std::fs;

use hypha_app::{Template, offered};
use hypha_domain::templates::FILE;
use hypha_testkit::fresh;

#[test]
fn the_built_in_templates_are_offered_beside_the_users_file() -> Result<(), Box<dyn Error>> {
    let home = fresh!("offered")?;
    let registry = home.join("projects");
    let first = offered(&registry)?.templates;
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
    let merged = offered(&registry)?.templates;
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
fn a_malformed_file_leaves_the_built_ins_with_the_problem_and_stays_as_it_is() -> Result<(), Box<dyn Error>> {
    let home = fresh!("offered-malformed")?;
    fs::write(home.join(FILE), "agent {brief}\n")?;
    let offer = offered(&home.join("projects"))?;
    assert_eq!(offer.templates.len(), 10);
    let problem = offer.problem.ok_or("no problem told")?;
    assert!(problem.starts_with("templates.txt line 1:"), "{problem}");
    assert_eq!(fs::read_to_string(home.join(FILE))?, "agent {brief}\n");
    assert_eq!(offered(&fresh!("offered-fine")?.join("projects"))?.problem, None);
    Ok(())
}

#[test]
fn a_file_that_cannot_be_read_leaves_the_built_ins_with_the_problem() -> Result<(), Box<dyn Error>> {
    let home = fresh!("offered-unread")?;
    fs::write(home.join(FILE), [0xff, 0xfe, 0x41])?;
    let offer = offered(&home.join("projects"))?;
    assert_eq!(offer.templates.len(), 10);
    let problem = offer.problem.ok_or("no problem told")?;
    assert!(problem.contains("must be a readable UTF-8 text file"), "{problem}");
    Ok(())
}
