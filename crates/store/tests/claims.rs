use std::error::Error;

use hypha_domain::kinds::Kind;
use hypha_domain::ranking::GRACE_SECONDS;
use hypha_domain::relations::Relation;
use hypha_domain::statuses::Status;
use hypha_domain::values::{Checkpoint, Claim, Link, Node};
use hypha_store::{Grab, Site, create, read, write};
use hypha_testkit::fresh;

const NOW: i64 = 10_000;
const LEASE: i64 = 900;

fn site(name: &str) -> Result<Site, Box<dyn Error>> {
    let site = create(&fresh!(name)?)?;
    write(&site, |ledger| {
        for (id, kind) in [
            ("g-0001", Kind::Goal),
            ("t-0001", Kind::Task),
            ("t-0002", Kind::Task),
            ("t-0003", Kind::Task),
            ("t-0004", Kind::Task),
            ("q-0001", Kind::Question),
        ] {
            ledger.insert_node(&Node::new(id, kind, "a title"))?;
        }
        ledger.insert_link(&Link::new("q-0001", Relation::Blocks, "t-0002"))?;
        ledger.insert_link(&Link::new("t-0004", Relation::Blocks, "t-0003"))?;
        ledger.set_status("t-0004", Status::Done, NOW)?;
        Ok(())
    })?;
    Ok(site)
}

fn grab<'a>(task: &'a str, owner: &'a str, session: u64, now: i64) -> Grab<'a> {
    Grab {
        task,
        owner,
        session,
        now,
        until: now + LEASE,
        force: false,
    }
}

fn claim(site: &Site, grab: &Grab<'_>) -> Result<Option<i64>, Box<dyn Error>> {
    Ok(write(site, |ledger| ledger.claim(grab))?)
}

fn node(site: &Site, id: &str) -> Result<Node, Box<dyn Error>> {
    Ok(read(site, |ledger| ledger.node(id))?.ok_or("no such node")?)
}

#[test]
fn a_claim_takes_an_open_task_and_records_who_holds_it() -> Result<(), Box<dyn Error>> {
    let site = site("claim")?;
    assert_eq!(claim(&site, &grab("t-0001", "b", u64::MAX, NOW))?, Some(1));
    let task = node(&site, "t-0001")?;
    let held = Claim {
        owner: "b".to_owned(),
        session: u64::MAX,
        lease_until: NOW + LEASE,
        taken_at: NOW,
    };
    assert_eq!(task.status, Status::Claimed);
    assert_eq!(task.claim, Some(held));
    assert_eq!((task.fence, task.version, task.updated_at), (1, 2, NOW));
    Ok(())
}

#[test]
fn the_claim_guard_refuses_a_goal_a_blocked_task_and_a_missing_one() -> Result<(), Box<dyn Error>> {
    let site = site("guard")?;
    for id in ["g-0001", "t-0002", "t-none"] {
        assert_eq!(claim(&site, &grab(id, "b", 0, NOW))?, None, "{id}");
    }
    assert_eq!(node(&site, "g-0001")?.status, Status::Open);
    assert_eq!(node(&site, "t-0002")?.version, 1);
    assert_eq!(claim(&site, &grab("t-0003", "b", 0, NOW))?, Some(1));
    write(&site, |ledger| ledger.set_status("q-0001", Status::Answered, NOW))?;
    assert_eq!(claim(&site, &grab("t-0002", "b", 0, NOW))?, Some(1));
    Ok(())
}

#[test]
fn a_live_claim_is_refused_and_an_expired_one_is_taken_over_with_a_higher_fence() -> Result<(), Box<dyn Error>> {
    let site = site("takeover")?;
    assert_eq!(claim(&site, &grab("t-0001", "b", 7, NOW))?, Some(1));
    let expiry = NOW + LEASE + GRACE_SECONDS;
    assert_eq!(claim(&site, &grab("t-0001", "c", 0, NOW + 60))?, None);
    assert_eq!(claim(&site, &grab("t-0001", "c", 0, expiry - 1))?, None);
    assert_eq!(
        node(&site, "t-0001")?.claim.map(|claim| claim.owner),
        Some("b".to_owned())
    );
    assert_eq!(claim(&site, &grab("t-0001", "c", 0, expiry))?, Some(2));
    let task = node(&site, "t-0001")?;
    assert_eq!(
        task.claim.map(|claim| (claim.owner, claim.session)),
        Some(("c".to_owned(), 0))
    );
    assert_eq!((task.fence, task.version), (2, 3));
    Ok(())
}

#[test]
fn a_forced_claim_takes_over_a_live_one() -> Result<(), Box<dyn Error>> {
    let site = site("forced")?;
    assert_eq!(claim(&site, &grab("t-0001", "b", 7, NOW))?, Some(1));
    let forced = Grab {
        force: true,
        ..grab("t-0001", "human", 0, NOW + 60)
    };
    assert_eq!(claim(&site, &forced)?, Some(2));
    assert_eq!(
        node(&site, "t-0001")?.claim.map(|claim| claim.owner),
        Some("human".to_owned())
    );
    let finished = Grab {
        force: true,
        ..grab("t-0004", "human", 0, NOW)
    };
    assert_eq!(claim(&site, &finished)?, None);
    Ok(())
}

#[test]
fn renewal_keeps_the_later_expiry_and_touches_only_the_callers_session() -> Result<(), Box<dyn Error>> {
    let site = site("renew")?;
    claim(&site, &grab("t-0001", "b", 7, NOW))?;
    claim(&site, &grab("t-0003", "b", 8, NOW))?;
    write(&site, |ledger| ledger.set_status("t-0004", Status::Open, NOW))?;
    claim(&site, &grab("t-0004", "c", 7, NOW))?;
    let renewed = write(&site, |ledger| {
        Ok([
            ledger.renew("b", 7, NOW + 2 * LEASE)?,
            ledger.renew("b", 7, NOW)?,
            ledger.renew("d", 7, NOW + 3 * LEASE)?,
        ])
    })?;
    assert_eq!(renewed, [1, 1, 0]);
    let leases: Vec<(i64, i64)> = ["t-0001", "t-0003", "t-0004"]
        .into_iter()
        .map(|id| node(&site, id).map(|task| (task.claim.map_or(0, |claim| claim.lease_until), task.version)))
        .collect::<Result<_, _>>()?;
    assert_eq!(leases, [(NOW + 2 * LEASE, 2), (NOW + LEASE, 2), (NOW + LEASE, 4)]);
    Ok(())
}

#[test]
fn renewing_one_task_keeps_the_later_expiry_and_touches_only_that_task_of_its_owner() -> Result<(), Box<dyn Error>> {
    let site = site("renew-task")?;
    claim(&site, &grab("t-0001", "b", 7, NOW))?;
    claim(&site, &grab("t-0003", "b", 7, NOW))?;
    let renewed = write(&site, |ledger| {
        Ok([
            ledger.renew_task("t-0001", "b", NOW + 2 * LEASE)?,
            ledger.renew_task("t-0001", "b", NOW)?,
            ledger.renew_task("t-0001", "c", NOW + 3 * LEASE)?,
            ledger.renew_task("g-0001", "b", NOW + 3 * LEASE)?,
        ])
    })?;
    assert_eq!(renewed, [true, true, false, false]);
    let leases: Vec<(i64, i64)> = ["t-0001", "t-0003"]
        .into_iter()
        .map(|id| node(&site, id).map(|task| (task.claim.map_or(0, |claim| claim.lease_until), task.version)))
        .collect::<Result<_, _>>()?;
    assert_eq!(leases, [(NOW + 2 * LEASE, 2), (NOW + LEASE, 2)]);
    Ok(())
}

#[test]
fn claims_of_an_actor_and_live_claims_with_their_grace() -> Result<(), Box<dyn Error>> {
    let site = site("claims")?;
    claim(&site, &grab("t-0001", "b", 0, NOW))?;
    claim(&site, &grab("t-0003", "b", 0, NOW - LEASE))?;
    let ids = |nodes: Vec<Node>| nodes.into_iter().map(|node| node.id).collect::<Vec<String>>();
    assert_eq!(ids(read(&site, |ledger| ledger.claims("b"))?), ["t-0001", "t-0003"]);
    assert_eq!(read(&site, |ledger| ledger.claims("c"))?, Vec::<Node>::new());
    assert_eq!(
        ids(read(&site, |ledger| ledger.live_claims(NOW + GRACE_SECONDS - 1))?),
        ["t-0001", "t-0003"]
    );
    assert_eq!(
        ids(read(&site, |ledger| ledger.live_claims(NOW + GRACE_SECONDS))?),
        ["t-0001"]
    );
    Ok(())
}

#[test]
fn checkpoints_of_a_task_come_newest_first_and_keep_their_late_flag() -> Result<(), Box<dyn Error>> {
    let site = site("checkpoints")?;
    let first = Checkpoint {
        task: "t-0001".to_owned(),
        seq: 3,
        at: NOW,
        agent: "b".to_owned(),
        done: "parsed".to_owned(),
        remaining: "tests".to_owned(),
        decisions: "none".to_owned(),
        uncertain: "speed".to_owned(),
        late: false,
    };
    let late = Checkpoint {
        seq: 9,
        agent: "c".to_owned(),
        late: true,
        ..first.clone()
    };
    let inserted = write(&site, |ledger| {
        Ok([
            ledger.insert_checkpoint(&first)?,
            ledger.insert_checkpoint(&late)?,
            ledger.insert_checkpoint(&first)?,
        ])
    })?;
    assert_eq!(inserted, [true, true, false]);
    assert_eq!(read(&site, |ledger| ledger.checkpoints("t-0001"))?, [late, first]);
    assert_eq!(
        read(&site, |ledger| ledger.checkpoints("t-0002"))?,
        Vec::<Checkpoint>::new()
    );
    Ok(())
}
