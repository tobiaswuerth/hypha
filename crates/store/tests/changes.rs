use std::error::Error;

use hypha_domain::values::{Agent, Change, Lease, OPERATIONS, Operation};
use hypha_store::{Site, create, read, write};
use hypha_testkit::fresh;

fn site(name: &str) -> Result<Site, Box<dyn Error>> {
    Ok(create(&fresh!(name)?)?)
}

fn change(entity: &str, operation: Operation) -> Change {
    Change {
        seq: 0,
        at: 100,
        actor: "a".to_owned(),
        entity: entity.to_owned(),
        operation,
        detail: format!("{} of {entity}", operation.name()),
    }
}

fn agent(name: &str, seen: i64) -> Agent {
    Agent {
        name: name.to_owned(),
        seen,
        last_at: 100,
        session: u64::MAX,
    }
}

fn lease(owner: &str, until: i64, seq: i64) -> Lease {
    Lease {
        name: "plan".to_owned(),
        owner: owner.to_owned(),
        until,
        seq,
    }
}

#[test]
fn appended_changes_count_up_and_read_back_in_order() -> Result<(), Box<dyn Error>> {
    let site = site("changes")?;
    assert_eq!(read(&site, |ledger| ledger.newest())?, 0);
    let appended = write(&site, |ledger| {
        OPERATIONS
            .iter()
            .enumerate()
            .map(|(index, &operation)| ledger.append(&change(&format!("t-000{}", index % 2), operation)))
            .collect::<Result<Vec<i64>, _>>()
    })?;
    let count = i64::try_from(OPERATIONS.len())?;
    assert_eq!(appended, (1..=count).collect::<Vec<i64>>());
    assert_eq!(read(&site, |ledger| ledger.newest())?, count);
    let all = read(&site, |ledger| ledger.changes(0))?;
    let expected: Vec<Change> = OPERATIONS
        .iter()
        .zip(1..)
        .map(|(&operation, seq)| Change {
            seq,
            ..change(&format!("t-000{}", (seq - 1) % 2), operation)
        })
        .collect();
    assert_eq!(all, expected);
    let later = read(&site, |ledger| ledger.changes(count - 2))?;
    assert_eq!(
        later.iter().map(|change| change.seq).collect::<Vec<i64>>(),
        [count - 1, count]
    );
    let history = read(&site, |ledger| ledger.history("t-0001"))?;
    assert_eq!(history.len(), OPERATIONS.len() / 2);
    assert!(
        history
            .iter()
            .all(|change| change.entity == "t-0001" && change.seq % 2 == 0)
    );
    Ok(())
}

#[test]
fn an_agent_registers_once_records_its_calls_and_never_moves_its_cursor_back() -> Result<(), Box<dyn Error>> {
    let site = site("agents")?;
    assert_eq!(read(&site, |ledger| ledger.agent("b"))?, None);
    let done = write(&site, |ledger| {
        Ok([
            ledger.register(&agent("b", 5))?,
            ledger.register(&agent("b", 9))?,
            ledger.register(&agent("a", 1))?,
            ledger.record("b", 42, 300)?,
            ledger.advance("b", 8)?,
            ledger.advance("b", 6)?,
            ledger.record("z", 42, 300)?,
            ledger.advance("z", 6)?,
        ])
    })?;
    assert_eq!(done, [true, false, true, true, true, true, false, false]);
    let expected = Agent {
        seen: 8,
        last_at: 300,
        session: 42,
        ..agent("b", 0)
    };
    assert_eq!(read(&site, |ledger| ledger.agent("b"))?, Some(expected.clone()));
    assert_eq!(read(&site, |ledger| ledger.agents())?, [agent("a", 1), expected]);
    Ok(())
}

#[test]
fn a_session_departs_only_while_it_is_the_agents_last() -> Result<(), Box<dyn Error>> {
    let site = site("departing")?;
    let departed = write(&site, |ledger| {
        ledger.register(&agent("b", 5))?;
        ledger.record("b", 42, 300)?;
        Ok([
            ledger.depart("b", 41)?,
            ledger.depart("b", 42)?,
            ledger.depart("b", 42)?,
            ledger.depart("z", 42)?,
        ])
    })?;
    assert_eq!(departed, [false, true, false, false]);
    let left = read(&site, |ledger| ledger.agent("b"))?.map(|agent| (agent.session, agent.last_at));
    assert_eq!(left, Some((0, 300)));
    Ok(())
}

#[test]
fn the_planning_lease_is_taken_when_free_expired_or_held_by_the_same_owner() -> Result<(), Box<dyn Error>> {
    let site = site("lease")?;
    assert_eq!(read(&site, |ledger| ledger.lease("plan"))?, None);
    let taken = write(&site, |ledger| {
        Ok([
            ledger.take_lease(&lease("b", 700, 3), 100)?,
            ledger.take_lease(&lease("c", 800, 4), 699)?,
            ledger.take_lease(&lease("b", 900, 5), 699)?,
            ledger.release_lease("plan", "c", 750)?,
        ])
    })?;
    assert_eq!(taken, [true, false, true, false]);
    assert_eq!(read(&site, |ledger| ledger.lease("plan"))?, Some(lease("b", 900, 5)));
    let released = write(&site, |ledger| ledger.release_lease("plan", "b", 750))?;
    assert!(released);
    assert_eq!(read(&site, |ledger| ledger.lease("plan"))?, Some(lease("b", 750, 5)));
    let after = write(&site, |ledger| ledger.take_lease(&lease("c", 1_400, 6), 800))?;
    assert!(after);
    assert_eq!(read(&site, |ledger| ledger.lease("plan"))?, Some(lease("c", 1_400, 6)));
    Ok(())
}

#[test]
fn a_planning_lease_is_dropped_only_by_its_owner() -> Result<(), Box<dyn Error>> {
    let site = site("dropped")?;
    let dropped = write(&site, |ledger| {
        ledger.take_lease(&lease("b", 700, 3), 100)?;
        Ok([ledger.drop_lease("plan", "c")?, ledger.drop_lease("plan", "b")?])
    })?;
    assert_eq!(dropped, [false, true]);
    assert_eq!(read(&site, |ledger| ledger.lease("plan"))?, None);
    Ok(())
}
