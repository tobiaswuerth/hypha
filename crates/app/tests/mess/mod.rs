use std::error::Error;

use hypha_app::Setting;
use hypha_domain::kinds::Kind;
use hypha_domain::relations::Relation;
use hypha_domain::statuses::Status;
use hypha_domain::values::{Link, Node};
use hypha_store::{find, write};

use crate::common::seed;

pub fn cited(id: &str, title: &str, area: &str) -> Node {
    Node {
        refs: vec![format!("src/{id}.rs#L1")],
        area: area.to_owned(),
        ..Node::new(id, Kind::Finding, title)
    }
}

pub fn messy(setting: &Setting) -> Result<(), Box<dyn Error>> {
    let met = Node {
        status: Status::Met,
        criterion: "tables load".to_owned(),
        ..Node::new("g-0001", Kind::Goal, "Load tables")
    };
    seed(setting, met, "human")?;
    seed(
        setting,
        Node::new("q-0001", Kind::Question, "Which tables first"),
        "human",
    )?;
    for id in ["t-0001", "t-0002", "t-0003"] {
        let waiting = Node {
            criterion: "the table loads".to_owned(),
            ..Node::new(id, Kind::Task, "Load one table")
        };
        seed(setting, waiting, "human")?;
    }
    for (id, title, area) in [
        ("f-0001", "Tables parse", "parser"),
        ("f-0002", "Tables parse well", "parser"),
        ("f-0003", "Rows load", "parser"),
        ("f-0004", "Rows load fast", "parser"),
        ("f-0005", "Cache is warm", ""),
        ("f-0006", "Disk is quick", ""),
        ("f-0007", "Network is slow", ""),
        ("f-0008", "Cache is cold", ""),
    ] {
        seed(setting, cited(id, title, area), "c")?;
    }
    let site = find(&setting.directory)?;
    write(&site, |ledger| {
        for id in ["t-0001", "t-0002", "t-0003"] {
            ledger.insert_link(&Link::new(id, Relation::PartOf, "g-0001"))?;
            ledger.insert_link(&Link::new("q-0001", Relation::Blocks, id))?;
        }
        ledger.insert_link(&Link::new("f-0006", Relation::Supports, "f-0005"))?;
        ledger.insert_link(&Link::new("f-0007", Relation::Opposes, "f-0005"))
    })?;
    Ok(())
}
