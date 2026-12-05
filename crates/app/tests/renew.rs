mod common;

use std::error::Error;
use std::path::PathBuf;

use common::{NOW, claim, named, project, seed};
use hypha_app::{ADD, Arguments, Call, MCP_LEASE_SECONDS, NEXT, REVIEW, Setting, depart, integrity, perform, renew};
use hypha_domain::answers::Code;
use hypha_domain::kinds::Kind;
use hypha_domain::planning::PLAN;
use hypha_domain::values::Node;
use hypha_store::{find, read};
use hypha_testkit::fresh;

#[test]
fn renewal_extends_the_claims_of_one_session_and_keeps_the_later_expiry() -> Result<(), Box<dyn Error>> {
    let setting = project("renewal")?;
    for id in ["t-0001", "t-0002", "t-0003", "t-0004"] {
        seed(&setting, Node::new(id, Kind::Task, "Parse tables"), "human")?;
    }
    claim(&setting, "t-0001", "a", 5, NOW + 100)?;
    claim(&setting, "t-0002", "a", 6, NOW + 100)?;
    claim(&setting, "t-0003", "b", 5, NOW + 100)?;
    claim(&setting, "t-0004", "a", 5, NOW + 10 * setting.lease)?;
    let of_a = named(&setting, "a", NOW).setting;
    assert_eq!(renew(&of_a, "a", 5, NOW + 50)?, 2);
    let site = find(&setting.directory)?;
    let mut leases = Vec::new();
    for id in ["t-0001", "t-0002", "t-0003", "t-0004"] {
        let task = read(&site, |ledger| ledger.node(id))?.ok_or("no such task")?;
        leases.extend(task.claim.map(|claim| claim.lease_until));
    }
    assert_eq!(
        leases,
        [NOW + 50 + setting.lease, NOW + 100, NOW + 100, NOW + 10 * setting.lease]
    );
    Ok(())
}

#[test]
fn a_session_that_departed_leaves_no_warning_for_the_next_session_of_its_agent() -> Result<(), Box<dyn Error>> {
    let setting = project("departing")?;
    let served = |session: u64| named(&setting, "a", NOW).in_session(session, "unused");
    perform(&REVIEW, &served(5))?;
    assert!(depart(&setting, "a", 5, NOW)?);
    assert!(!depart(&setting, "a", 5, NOW)?);
    let restarted = perform(&REVIEW, &served(6))?;
    assert!(!restarted.contains("another process"), "{restarted}");
    let beside = perform(&REVIEW, &served(7))?;
    assert!(beside.contains("! another process also acts as a"), "{beside}");
    Ok(())
}

fn claiming(call: &Call) -> Call {
    Call {
        arguments: Arguments::default().with("claim", true),
        ..call.clone()
    }
}

fn planning(name: &str) -> Result<Setting, Box<dyn Error>> {
    let setting = project(name)?;
    let goal = Node {
        criterion: "tables load".to_owned(),
        ..Node::new("g-0001", Kind::Goal, "Tables load")
    };
    seed(&setting, goal, "human")?;
    let planner = named(&setting, "a", NOW).in_session(5, "unused");
    let offered = perform(&NEXT, &claiming(&planner))?;
    assert!(offered.contains("the planning lease is yours"), "{offered}");
    let waiting = perform(&NEXT, &claiming(&named(&setting, "b", NOW + 60)))?;
    assert!(
        waiting.starts_with("nothing ready: a plans what comes next"),
        "{waiting}"
    );
    Ok(setting)
}

#[test]
fn a_session_that_departs_without_planning_hands_the_round_to_the_next_agent() -> Result<(), Box<dyn Error>> {
    let setting = planning("abandoned-round")?;
    assert!(depart(&setting, "a", 5, NOW + 120)?);
    let taken = perform(&NEXT, &claiming(&named(&setting, "b", NOW + 180)))?;
    assert!(taken.contains("the planning lease is yours"), "{taken}");
    Ok(())
}

#[test]
fn a_session_that_departs_after_planning_ends_its_round() -> Result<(), Box<dyn Error>> {
    let setting = planning("ended-round")?;
    let planner = named(&setting, "a", NOW + 90).in_session(5, "unused");
    let task = Arguments::default()
        .with("kind", "task")
        .with("title", "Parse tables")
        .with("parent", "g-0001")
        .with("criterion", "tables parse");
    perform(
        &ADD,
        &Call {
            arguments: task,
            ..planner
        },
    )?;
    assert!(depart(&setting, "a", 5, NOW + 120)?);
    let site = find(&setting.directory)?;
    let lease = read(&site, |ledger| ledger.lease(PLAN))?.map(|held| (held.owner, held.until));
    assert_eq!(lease, Some(("a".to_owned(), NOW + 120)));
    Ok(())
}

#[test]
fn renewal_without_a_project_fails_as_missing() -> Result<(), Box<dyn Error>> {
    let away = Setting {
        directory: fresh!("no-project")?,
        agent: Some("a".to_owned()),
        role: None,
        lease: MCP_LEASE_SECONDS,
        run_end: None,
        home: PathBuf::new(),
    };
    let failure = renew(&away, "a", 5, NOW).err().ok_or("renewed without a project")?;
    assert_eq!(failure.code, Code::Missing);
    Ok(())
}

#[test]
fn the_integrity_check_of_a_sound_store_says_ok() -> Result<(), Box<dyn Error>> {
    let setting = project("integrity")?;
    assert_eq!(integrity(&setting)?, ["ok"]);
    Ok(())
}
