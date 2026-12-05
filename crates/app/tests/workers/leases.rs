use std::error::Error;

use hypha_app::{Arguments, CHECKPOINT, CLI_LEASE_SECONDS, Call, NEXT, SHOW, Setting, perform, renew, work};
use hypha_domain::leases::RUN_GRACE_SECONDS;
use hypha_store::{find, read};

use super::{Act, order, tables, worker};
use crate::common::{NOW, claim, named, project};

const ENDS: i64 = NOW + 300;
const LAPSE: i64 = ENDS + RUN_GRACE_SECONDS;

fn running(setting: &Setting) -> Setting {
    Setting {
        run_end: Some(ENDS),
        ..setting.clone()
    }
}

fn lapse_of(setting: &Setting) -> Result<Option<i64>, Box<dyn Error>> {
    let site = find(&setting.directory)?;
    let task = read(&site, |ledger| ledger.node("t-0001"))?.ok_or("no such task")?;
    Ok(task.claim.map(|held| held.lease_until))
}

#[test]
fn the_claim_made_for_a_run_and_every_beat_of_it_last_until_the_end_of_the_run_and_its_grace()
-> Result<(), Box<dyn Error>> {
    let setting = project("lease-run")?;
    tables(&setting)?;
    let hand = worker(&setting, Act::Hangs);
    work(&setting, &order("a"), &hand)?;
    assert_eq!(hand.ends.get(), ENDS);
    let leases = hand.leases.borrow().clone();
    assert!(leases.len() > 100, "{}", leases.len());
    assert!(leases.iter().all(|lapse| *lapse == LAPSE), "{leases:?}");
    Ok(())
}

#[test]
fn a_claim_by_hand_keeps_the_lease_of_the_command_line() -> Result<(), Box<dyn Error>> {
    let setting = project("lease-hand")?;
    tables(&setting)?;
    let taking = Call {
        arguments: Arguments::default().with("task", "t-0001"),
        ..named(&setting, "h", NOW)
    };
    perform(&NEXT, &taking)?;
    assert_eq!(lapse_of(&setting)?, Some(NOW + CLI_LEASE_SECONDS));
    Ok(())
}

#[test]
fn the_agent_of_a_run_claims_and_renews_until_the_end_of_its_run_and_never_past_it() -> Result<(), Box<dyn Error>> {
    let setting = project("lease-agent")?;
    tables(&setting)?;
    let taking = Call {
        arguments: Arguments::default().with("task", "t-0001"),
        ..named(&running(&setting), "a", NOW)
    };
    perform(&NEXT, &taking)?;
    assert_eq!(lapse_of(&setting)?, Some(LAPSE));
    let later = Call {
        arguments: Arguments::default().with("task", "t-0001").with("done", "split rows"),
        ..named(&running(&setting), "a", NOW + 200)
    };
    perform(&CHECKPOINT, &later)?;
    assert_eq!(lapse_of(&setting)?, Some(LAPSE));
    assert_eq!(renew(&running(&setting), "a", 0, NOW + 250)?, 1);
    assert_eq!(lapse_of(&setting)?, Some(LAPSE));
    Ok(())
}

#[test]
fn a_renewal_by_a_call_of_the_run_extends_a_shorter_claim_to_the_end_of_the_run() -> Result<(), Box<dyn Error>> {
    let setting = project("lease-tail")?;
    tables(&setting)?;
    claim(&setting, "t-0001", "a", 5, NOW + 100)?;
    let looking = Call {
        session: 5,
        arguments: Arguments::default().with("id", "t-0001"),
        ..named(&running(&setting), "a", NOW + 10)
    };
    perform(&SHOW, &looking)?;
    assert_eq!(lapse_of(&setting)?, Some(LAPSE));
    Ok(())
}
