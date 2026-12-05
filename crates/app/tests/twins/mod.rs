use std::error::Error;
use std::ops::Range;

use hypha_app::Setting;
use hypha_domain::values::Node;
use hypha_store::{find, write};

use crate::common::seed;
use crate::mess::cited;

const TITLES: [&str; 5] = [
    "Parser reads tables",
    "Writer emits rows",
    "Cache holds pages",
    "Queue drains jobs",
    "Index keeps keys",
];

fn twin(set: usize, suffix: &str) -> Result<Node, Box<dyn Error>> {
    let title = TITLES.get(set).ok_or("no such set of twins")?;
    let said = if suffix == "a" {
        (*title).to_owned()
    } else {
        format!("{title} fast")
    };
    Ok(cited(&format!("f-{set}{suffix}"), &said, &format!("area-{set}")))
}

pub fn twins(setting: &Setting, sets: Range<usize>) -> Result<(), Box<dyn Error>> {
    for set in sets {
        for suffix in ["a", "b"] {
            seed(setting, twin(set, suffix)?, "c")?;
        }
    }
    Ok(())
}

pub fn unlogged(setting: &Setting, sets: Range<usize>) -> Result<(), Box<dyn Error>> {
    let site = find(&setting.directory)?;
    for set in sets {
        for suffix in ["a", "b"] {
            let node = twin(set, suffix)?;
            write(&site, |ledger| {
                let stored = Node {
                    created_seq: ledger.newest()? + 1,
                    ..node
                };
                ledger.insert_node(&stored).map(|_| ())
            })?;
        }
    }
    Ok(())
}
