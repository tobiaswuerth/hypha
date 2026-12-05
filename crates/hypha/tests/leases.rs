mod common;
mod projects;

use std::error::Error;

use common::{hypha, said};
use projects::{goal, shown, step};

const RUN_END: &str = "HYPHA_RUN_END";
const LONG_AGO: &str = "1000000000";

#[test]
fn a_claim_by_hand_holds_for_an_hour() -> Result<(), Box<dyn Error>> {
    let (folder, goal) = goal("lease-hand")?;
    let task = step(&folder, &goal)?;
    let (claimed, _, complained) = said(&hypha(&folder, Some("a")).args(["next", "--task", &task]).output()?);
    assert!(claimed, "{complained}");
    let held = shown(&folder, &task)?;
    assert!(
        held.contains("by a · 59 min left") || held.contains("by a · 1 h left"),
        "{held}"
    );
    Ok(())
}

#[test]
fn a_claim_in_a_run_ends_with_the_run() -> Result<(), Box<dyn Error>> {
    let (folder, goal) = goal("lease-run")?;
    let task = step(&folder, &goal)?;
    let (claimed, _, complained) = said(
        &hypha(&folder, Some("a"))
            .env(RUN_END, LONG_AGO)
            .args(["next", "--task", &task])
            .output()?,
    );
    assert!(claimed, "{complained}");
    let held = shown(&folder, &task)?;
    assert!(held.contains("by a · expired "), "{held}");
    Ok(())
}

#[test]
fn an_end_that_is_no_time_is_refused_with_the_fix() -> Result<(), Box<dyn Error>> {
    let (folder, _) = goal("lease-bad")?;
    let (listed, told, complained) = said(&hypha(&folder, None).env(RUN_END, "soon").arg("orient").output()?);
    assert!(!listed);
    assert_eq!(told, "");
    assert!(
        complained.starts_with("error: HYPHA_RUN_END is \"soon\", which is no time: leave it unset"),
        "{complained}"
    );
    Ok(())
}
