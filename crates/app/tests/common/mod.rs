use std::error::Error;
use std::path::PathBuf;

use hypha_app::{Arguments, CLI_LEASE_SECONDS, Call, INIT, Setting, perform};
use hypha_domain::values::{Change, Node, Operation};
use hypha_store::{Grab, find, write};
use hypha_testkit::fresh;

pub const NOW: i64 = 100_000;

pub fn project(name: &str) -> Result<Setting, Box<dyn Error>> {
    let setting = Setting {
        directory: fresh!(name)?,
        agent: None,
        role: None,
        lease: CLI_LEASE_SECONDS,
        run_end: None,
        home: PathBuf::new(),
    };
    perform(&INIT, &Call::new(setting.clone(), NOW, 1, Arguments::default()))?;
    Ok(setting)
}

pub fn named(setting: &Setting, agent: &str, now: i64) -> Call {
    let named = Setting {
        agent: Some(agent.to_owned()),
        ..setting.clone()
    };
    Call::new(named, now, 3, Arguments::default())
}

pub fn seed(setting: &Setting, node: Node, actor: &str) -> Result<(), Box<dyn Error>> {
    let site = find(&setting.directory)?;
    write(&site, |ledger| {
        let created = Node {
            created_seq: ledger.newest()? + 1,
            created_at: NOW,
            updated_at: NOW,
            author: actor.to_owned(),
            ..node
        };
        ledger.insert_node(&created)?;
        let change = Change {
            seq: 0,
            at: NOW,
            actor: actor.to_owned(),
            entity: created.id,
            operation: Operation::Add,
            detail: String::new(),
        };
        ledger.append(&change)
    })?;
    Ok(())
}

pub fn claim(setting: &Setting, task: &str, owner: &str, session: u64, until: i64) -> Result<(), Box<dyn Error>> {
    let site = find(&setting.directory)?;
    let grab = Grab {
        task,
        owner,
        session,
        now: NOW,
        until,
        force: false,
    };
    let fence = write(&site, |ledger| ledger.claim(&grab))?;
    assert!(fence.is_some(), "{owner} could not claim {task}");
    Ok(())
}
