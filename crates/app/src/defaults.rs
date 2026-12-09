use std::path::Path;

use hypha_domain::answers::{Code, Failure};
use hypha_domain::defaults::{Defaults, assignments, describe, kept, missing, parse, written};
use hypha_domain::drive::drive;
use hypha_store::{Ledger, default_drive, find, keep_default_drive, write};

const TOOK: &str = "took your default scheduler setup";
const NONE_YET: &str =
    "no default scheduler setup yet: run hypha drive --save-default in a project that is set up as you like";

pub fn scheduler(home: &Path) -> Result<Option<Defaults>, Failure> {
    let Some(text) = default_drive(home)? else {
        return Ok(None);
    };
    parse(&text).map(Some).map_err(|failure| {
        let message = format!(
            "{}: fix or delete {}, or write it anew with hypha drive --save-default",
            failure.message,
            home.join(hypha_domain::defaults::FILE).display()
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
    let Some(defaults) = scheduler(home)? else {
        return Ok(String::new());
    };
    let wanted = missing(&defaults, &ledger.settings()?);
    applied(ledger, &wanted)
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
    let defaults = kept(&drive(&ledger.settings()?));
    let path = keep_default_drive(home, &written(&defaults))?;
    Ok(format!(
        "kept as your default scheduler setup in {}: {}",
        path.display(),
        describe(&defaults)
    ))
}
