use std::error::Error;
use std::io::Write;

use hypha_domain::kinds::Kind;
use hypha_domain::proofs::Proof;
use hypha_domain::values::Node;
use hypha_store::{CHECKS, create, open_proof_log, read, read_proof_log, write};
use hypha_testkit::fresh;

#[test]
fn a_goal_keeps_its_check_and_the_last_result_of_that_check() -> Result<(), Box<dyn Error>> {
    let site = create(&fresh!("proof")?)?;
    write(&site, |ledger| {
        ledger.insert_node(&Node::new("g-0001", Kind::Goal, "Tables load"))?;
        ledger.set_check("g-0001", "cargo test")
    })?;
    assert_eq!(
        read(&site, |ledger| ledger.proofs())?,
        [Proof::new("g-0001", "cargo test")]
    );
    write(&site, |ledger| ledger.begin_proof("g-0001", "cargo test", 4, 900))?;
    let begun = Proof {
        seq: 4,
        at: 900,
        ..Proof::new("g-0001", "cargo test")
    };
    assert_eq!(read(&site, |ledger| ledger.proof("g-0001"))?, Some(begun.clone()));
    assert!(write(&site, |ledger| ledger.end_proof(
        "g-0001",
        "cargo test",
        true,
        "exit 0: ok"
    ))?);
    let ended = Proof {
        passed: true,
        said: "exit 0: ok".to_owned(),
        ..begun
    };
    assert_eq!(read(&site, |ledger| ledger.proof("g-0001"))?, Some(ended.clone()));
    write(&site, |ledger| ledger.begin_proof("g-0001", "cargo build", 9, 990))?;
    assert!(!write(&site, |ledger| ledger.end_proof(
        "g-0001",
        "cargo build",
        false,
        "exit 1"
    ))?);
    assert_eq!(read(&site, |ledger| ledger.proof("g-0001"))?, Some(ended));
    write(&site, |ledger| ledger.set_check("g-0001", "cargo test --all"))?;
    assert_eq!(
        read(&site, |ledger| ledger.proof("g-0001"))?,
        Some(Proof::new("g-0001", "cargo test --all"))
    );
    assert_eq!(read(&site, |ledger| ledger.proof("g-0002"))?, None);
    Ok(())
}

#[test]
fn a_check_writes_into_its_own_log_and_is_read_back_from_its_end() -> Result<(), Box<dyn Error>> {
    let site = create(&fresh!("proof-log")?)?;
    let mut log = open_proof_log(&site, "g-0001")?;
    assert_eq!(log.path, site.store.with_file_name(CHECKS).join("g-0001.log"));
    log.file.write_all(format!("{}tail\n", "x".repeat(70_000)).as_bytes())?;
    let said = read_proof_log(&site, "g-0001")?;
    assert!(said.ends_with("xtail\n"), "{}", said.len());
    assert!(said.len() <= 8_192, "{}", said.len());
    let mut again = open_proof_log(&site, "g-0001")?;
    again.file.write_all(b"fresh\n")?;
    assert_eq!(read_proof_log(&site, "g-0001")?, "fresh\n");
    assert_eq!(read_proof_log(&site, "g-0002")?, "");
    Ok(())
}
