use std::error::Error;
use std::fs;
use std::path::Path;
use std::thread;

use hypha_domain::answers::Code;
use hypha_store::{ARRANGEMENT, FOLDER, MOST_STAGED, create, keep_default_arrangement, keep_project_arrangement};
use hypha_testkit::fresh;

const WRITERS: usize = 8;
const WRITES: usize = 20;
const TEXT_BYTES: usize = 65_536;

fn left(folder: &Path) -> Result<Vec<String>, Box<dyn Error>> {
    let mut names: Vec<String> = fs::read_dir(folder)?
        .map(|entry| entry.map(|entry| entry.file_name().to_string_lossy().into_owned()))
        .collect::<Result<_, _>>()?;
    names.sort();
    Ok(names)
}

#[test]
fn writers_of_one_file_at_once_each_succeed_and_leave_one_of_their_texts_whole() -> Result<(), Box<dyn Error>> {
    let home = fresh!("staging-race")?;
    let registry = home.join("projects");
    let texts: Vec<String> = (0..WRITERS)
        .map(|writer| writer.to_string().repeat(TEXT_BYTES))
        .collect();
    let outcomes: Vec<Option<Result<(), String>>> = thread::scope(|scope| {
        let writers: Vec<_> = texts
            .iter()
            .map(|text| {
                let registry = &registry;
                scope.spawn(move || {
                    (0..WRITES)
                        .try_for_each(|_| keep_default_arrangement(registry, text).map_err(|failure| failure.message))
                })
            })
            .collect();
        writers.into_iter().map(|writer| writer.join().ok()).collect()
    });
    for outcome in outcomes {
        assert_eq!(outcome, Some(Ok(())));
    }
    let kept = fs::read_to_string(home.join(ARRANGEMENT))?;
    assert!(texts.contains(&kept), "the file holds a mix of {} bytes", kept.len());
    assert_eq!(left(&home)?, [ARRANGEMENT]);
    Ok(())
}

#[test]
fn a_write_left_unfinished_is_passed_over_and_kept_as_it_is() -> Result<(), Box<dyn Error>> {
    let home = fresh!("staging-leftover")?;
    let registry = home.join("projects");
    let leftover = home.join("layout.hypha-new-0");
    fs::write(&leftover, "half")?;
    keep_default_arrangement(&registry, "{\"a\":1}")?;
    assert_eq!(fs::read_to_string(home.join(ARRANGEMENT))?, "{\"a\":1}");
    assert_eq!(fs::read_to_string(&leftover)?, "half");
    assert_eq!(left(&home)?, ["layout.hypha-new-0", ARRANGEMENT]);
    Ok(())
}

#[test]
fn when_every_staged_name_is_taken_the_write_fails_and_names_what_to_delete() -> Result<(), Box<dyn Error>> {
    let home = fresh!("staging-full")?;
    let registry = home.join("projects");
    for number in 0..MOST_STAGED {
        fs::write(home.join(format!("layout.hypha-new-{number}")), "half")?;
    }
    let failure = keep_default_arrangement(&registry, "{}")
        .err()
        .ok_or("wrote with every staged name taken")?;
    assert_eq!(failure.code, Code::Storage);
    let pattern = home.join("layout.hypha-new-*");
    assert_eq!(
        failure.message,
        format!(
            "{MOST_STAGED} unfinished writes of {} are left beside it: delete {} while no Hypha command runs",
            home.join(ARRANGEMENT).display(),
            pattern.display()
        )
    );
    assert!(!home.join(ARRANGEMENT).exists());
    Ok(())
}

#[test]
fn a_write_into_a_folder_that_is_gone_fails_with_the_reason_the_system_gives() -> Result<(), Box<dyn Error>> {
    let project = fresh!("staging-gone")?;
    let site = create(&project)?;
    fs::remove_dir_all(project.join(FOLDER))?;
    let failure = keep_project_arrangement(&site, "{}")
        .err()
        .ok_or("wrote into a folder that is gone")?;
    assert_eq!(failure.code, Code::Storage);
    assert!(!failure.message.contains("unfinished writes"), "{}", failure.message);
    assert!(failure.message.contains(ARRANGEMENT), "{}", failure.message);
    Ok(())
}
