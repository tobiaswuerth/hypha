use std::path::Path;

use hypha_domain::answers::{Code, Failure};
use hypha_domain::defaults::{Defaults, FILE, assignments, describe, kept, missing, parse, written};
use hypha_domain::drive::drive;
use hypha_store::{Ledger, default_drive, find, keep_default_drive, write};

const TOOK: &str = "took your default scheduler setup";
const NOT_TAKEN: &str = "your default scheduler setup was not taken";
const NONE_YET: &str =
    "no default scheduler setup yet: run hypha drive --save-default in a project that is set up as you like";
const NO_COMMAND: &str = "this project has no command to keep as your default: set one first with hypha drive \
                          --command \"<command>\", or under Scheduler in Settings, then save the default";

pub fn scheduler(home: &Path) -> Result<Option<Defaults>, Failure> {
    let Some(text) = default_drive(home)? else {
        return Ok(None);
    };
    parse(&text).map(Some).map_err(|failure| {
        let message = format!(
            "{}: fix or delete {}, or write it anew with hypha drive --save-default",
            failure.message,
            home.join(FILE).display()
        );
        Failure::new(failure.code, message)
    })
}

fn applied(ledger: &mut Ledger<'_>, taken: &Defaults) -> Result<String, Failure> {
    let wanted = assignments(taken);
    if wanted.is_empty() {
        return Ok(String::new());
    }
    for (key, value) in wanted {
        ledger.set(key, &value)?;
    }
    Ok(format!("{TOOK}: {}", describe(taken)))
}

pub fn adopted(ledger: &mut Ledger<'_>, home: &Path) -> Result<String, Failure> {
    let settings = ledger.settings()?;
    if !drive(&settings).command.trim().is_empty() {
        return Ok(String::new());
    }
    match scheduler(home) {
        Ok(Some(defaults)) => applied(ledger, &missing(&defaults, &settings)),
        Ok(None) => Ok(String::new()),
        Err(failure) => Ok(format!("{NOT_TAKEN}: {}", failure.message)),
    }
}

pub fn adopt(directory: &Path, home: &Path) -> Result<String, Failure> {
    let site = find(directory)?;
    write(&site, |ledger| adopted(ledger, home))
}

pub fn used(ledger: &mut Ledger<'_>, home: &Path) -> Result<String, Failure> {
    let defaults = scheduler(home)?.ok_or_else(|| Failure::new(Code::Missing, NONE_YET))?;
    applied(ledger, &defaults)
}

pub fn saved(ledger: &Ledger<'_>, home: &Path) -> Result<String, Failure> {
    let current = drive(&ledger.settings()?);
    if current.command.trim().is_empty() {
        return Err(Failure::new(Code::Argument, NO_COMMAND));
    }
    let defaults = kept(&current);
    let path = keep_default_drive(home, &written(&defaults))?;
    Ok(format!(
        "kept as your default scheduler setup in {}: {}",
        path.display(),
        describe(&defaults)
    ))
}
