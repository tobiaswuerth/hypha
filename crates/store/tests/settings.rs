use std::error::Error;

use hypha_store::{create, read, write};
use hypha_testkit::fresh;

#[test]
fn a_new_project_has_no_settings() -> Result<(), Box<dyn Error>> {
    let site = create(&fresh!("settings-none")?)?;
    assert_eq!(read(&site, |ledger| ledger.settings())?, []);
    Ok(())
}

#[test]
fn a_setting_that_is_unset_is_gone_and_one_that_was_never_set_stays_absent() -> Result<(), Box<dyn Error>> {
    let site = create(&fresh!("settings-unset")?)?;
    write(&site, |ledger| {
        ledger.set("on", "1")?;
        ledger.set("policy.reviews", "3")?;
        ledger.unset("policy.reviews")?;
        ledger.unset("policy.silent")
    })?;
    let expected = [("on".to_owned(), "1".to_owned())];
    assert_eq!(read(&site, |ledger| ledger.settings())?, expected);
    Ok(())
}

#[test]
fn a_setting_is_kept_by_name_and_set_again_in_place() -> Result<(), Box<dyn Error>> {
    let site = create(&fresh!("settings")?)?;
    write(&site, |ledger| {
        ledger.set("on", "1")?;
        ledger.set("command", "agent {file}")?;
        ledger.set("on", "0")
    })?;
    let expected = [
        ("command".to_owned(), "agent {file}".to_owned()),
        ("on".to_owned(), "0".to_owned()),
    ];
    assert_eq!(read(&site, |ledger| ledger.settings())?, expected);
    Ok(())
}
