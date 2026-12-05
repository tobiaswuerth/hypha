use std::error::Error;
use std::fs;

use hypha_app::{Arranged, arrange, arrange_default, arranged, unarrange};
use hypha_domain::answers::Code;
use hypha_store::{ARRANGEMENT, FOLDER, create};
use hypha_testkit::fresh;

#[test]
fn a_project_answers_its_own_layout_and_the_default_apart() -> Result<(), Box<dyn Error>> {
    let folder = fresh!("arranged")?;
    create(&folder)?;
    let registry = folder.join("projects");
    let none = Arranged {
        project: None,
        default: None,
    };
    assert_eq!(arranged(&folder, &registry)?, none);
    arrange_default(&registry, "{\"d\":1}")?;
    assert_eq!(
        arranged(&folder, &registry)?,
        Arranged {
            project: None,
            default: Some("{\"d\":1}".to_owned())
        }
    );
    arrange(&folder, "{\"p\":1}")?;
    assert_eq!(fs::read_to_string(folder.join(FOLDER).join(ARRANGEMENT))?, "{\"p\":1}");
    assert_eq!(
        arranged(&folder, &registry)?,
        Arranged {
            project: Some("{\"p\":1}".to_owned()),
            default: Some("{\"d\":1}".to_owned())
        }
    );
    unarrange(&folder)?;
    assert_eq!(arranged(&folder, &registry)?.project, None);
    Ok(())
}

#[test]
fn a_folder_in_a_project_is_enough_and_one_in_none_is_refused() -> Result<(), Box<dyn Error>> {
    let folder = fresh!("arranged-below")?;
    create(&folder)?;
    let below = folder.join("src");
    fs::create_dir_all(&below)?;
    arrange(&below, "{\"p\":2}")?;
    assert_eq!(
        arranged(&below, &folder.join("projects"))?.project,
        Some("{\"p\":2}".to_owned())
    );
    let barren = fresh!("arranged-barren")?;
    for refused in [
        arranged(&barren, &barren.join("projects")).err(),
        arrange(&barren, "{}").err(),
        unarrange(&barren).err(),
    ] {
        assert_eq!(
            refused.ok_or("accepted a folder without a project")?.code,
            Code::Missing
        );
    }
    Ok(())
}
