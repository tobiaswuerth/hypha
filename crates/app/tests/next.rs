mod acts;
mod common;

use std::error::Error;

use acts::{act, added, stored};
use common::{NOW, claim, named, project, seed};
use hypha_app::{Arguments, CLI_LEASE_SECONDS, Call, NEXT, ORIENT, perform};
use hypha_domain::answers::{Code, Failure};
use hypha_domain::kinds::Kind;
use hypha_domain::planning::PLAN;
use hypha_domain::ranking::{GRACE_SECONDS, STALE_SECONDS};
use hypha_domain::relations::Relation;
use hypha_domain::render::next::PARTED;
use hypha_domain::statuses::Status;
use hypha_domain::values::{Link, Node, Operation};
use hypha_domain::work::UNNAMED_CLAIM;
use hypha_store::{find, read, write};

fn task(id: &str, area: &str, priority: i64) -> Node {
    Node {
        area: area.to_owned(),
        priority,
        ..Node::new(id, Kind::Task, "Parse tables")
    }
}

fn first<T>(outcome: Result<T, Failure>) -> Option<(Code, String)> {
    outcome.err().map(|failure| {
        (
            failure.code,
            failure.message.lines().next().unwrap_or_default().to_owned(),
        )
    })
}

fn claimed() -> Arguments {
    Arguments::default().with("claim", true)
}

fn on(id: &str) -> Arguments {
    Arguments::default().with("task", id)
}

#[test]
fn ready_tasks_are_listed_best_first_within_an_area_and_a_count() -> Result<(), Box<dyn Error>> {
    let setting = project("listing")?;
    seed(&setting, task("t-0001", "ingest", 2), "human")?;
    seed(&setting, task("t-0002", "eval", 2), "human")?;
    let call = named(&setting, "a", NOW);
    let urgent = Arguments::default()
        .with("area", "ingest/pdf")
        .with("priority", 1_i64)
        .with("criterion", "pdf tables parse");
    let pdf = added(&named(&setting, "human", NOW), "task", "Parse pdf tables", urgent)?;
    let all = act(&NEXT, &call, Arguments::default())?;
    assert!(all.starts_with(&format!(
        "ready: 3 tasks, best first\n{pdf} p1 \"Parse pdf tables\"\nt-0001 p2 \"Parse tables\"\nt-0002 p2 \"Parse \
         tables\"\nclaim the first with hypha next --claim"
    )));
    let ingest = act(
        &NEXT,
        &call,
        Arguments::default().with("area", "Ingest/").with("count", 1_i64),
    )?;
    assert!(ingest.starts_with(&format!(
        "ready: 2 tasks, best first\n{pdf} p1 \"Parse pdf tables\"\n1 more: hypha next"
    )));
    let unnamed = perform(&NEXT, &Call::new(setting.clone(), NOW, 3, Arguments::default()))?;
    assert!(unnamed.starts_with("ready: 3 tasks"));
    assert!(!unnamed.contains("SINCE YOUR LAST CALL"));
    Ok(())
}

#[test]
fn a_claim_takes_the_best_ready_task_and_a_second_claim_names_the_first() -> Result<(), Box<dyn Error>> {
    let setting = project("claiming")?;
    seed(&setting, task("t-0001", "ingest", 1), "human")?;
    seed(&setting, task("t-0002", "eval", 2), "human")?;
    let call = named(&setting, "a", NOW);
    let answer = act(&NEXT, &call, claimed())?;
    assert!(
        answer.starts_with(
            "claimed t-0001 with fence 1\nt-0001 task claimed v2 p1 \"Parse tables\"\narea       ingest\n"
        )
    );
    assert!(answer.contains("\nclaimed    by a · 1 h left · fence 1\n"), "{answer}");
    let held = stored(&setting, "t-0001")?;
    let lease = held
        .claim
        .as_ref()
        .map(|claim| (claim.owner.as_str(), claim.lease_until));
    assert_eq!(lease, Some(("a", NOW + CLI_LEASE_SECONDS)));
    let again = act(&NEXT, &named(&setting, "a", NOW + 60), claimed())?;
    assert!(again.starts_with(
        "you hold t-0001 \"Parse tables\" · 59 min left · fence 1\nconclude or release t-0001 first with hypha \
         conclude, or pass --task <id> to take a second\n"
    ));
    let site = find(&setting.directory)?;
    let history = read(&site, |ledger| ledger.history("t-0001"))?;
    let last = history
        .last()
        .map(|change| (change.operation, change.actor.as_str(), change.detail.as_str()));
    assert_eq!(last, Some((Operation::Claim, "a", "")));
    let human = Call::new(setting.clone(), NOW, 3, claimed());
    assert_eq!(
        first(perform(&NEXT, &human)),
        Some((Code::Refused, UNNAMED_CLAIM.to_owned()))
    );
    let by_id = Call::new(setting, NOW, 3, on("t-0002"));
    assert_eq!(
        first(perform(&NEXT, &by_id)),
        Some((Code::Refused, UNNAMED_CLAIM.to_owned()))
    );
    Ok(())
}

#[test]
fn a_task_is_claimed_by_its_id_unless_it_is_no_task_settled_or_blocked() -> Result<(), Box<dyn Error>> {
    let setting = project("naming")?;
    seed(&setting, Node::new("g-0001", Kind::Goal, "Tables load"), "human")?;
    seed(&setting, task("t-0001", "", 2), "human")?;
    seed(&setting, task("t-0002", "", 2), "human")?;
    let done = Node {
        status: Status::Done,
        ..task("t-0003", "", 2)
    };
    seed(&setting, done, "human")?;
    let site = find(&setting.directory)?;
    write(&site, |ledger| {
        ledger.insert_link(&Link::new("t-0001", Relation::Blocks, "t-0002"))
    })?;
    let call = named(&setting, "a", NOW);
    let refusals = [
        ("g-0001", Code::Refused, "g-0001 is a goal, not a task"),
        ("t-0002", Code::Refused, "t-0002 waits on t-0001 open \"Parse tables\""),
        ("t-0003", Code::Refused, "t-0003 is done already"),
        ("t-zzzz", Code::Missing, "no node t-zzzz"),
    ];
    for (id, code, start) in refusals {
        let refused = first(act(&NEXT, &call, on(id)));
        assert_eq!(refused.as_ref().map(|(found, _)| *found), Some(code), "{id}");
        assert!(refused.is_some_and(|(_, message)| message.starts_with(start)), "{id}");
    }
    let answer = act(&NEXT, &call, on("t-0001"))?;
    assert!(answer.starts_with("claimed t-0001 with fence 1\n"));
    let again = act(&NEXT, &named(&setting, "a", NOW + 1), on("t-0001"))?;
    assert!(again.starts_with("you hold t-0001 already, with fence 1\nt-0001 task claimed v2"));
    let other = named(&setting, "a", NOW + 2).in_session(5, "unused");
    let moved = act(&NEXT, &other, on("t-0001"))?;
    assert!(moved.starts_with("claimed t-0001 with fence 2, taken over from a\n"));
    assert_eq!(stored(&setting, "t-0001")?.claim.map(|claim| claim.session), Some(5));
    Ok(())
}

#[test]
fn a_live_claim_of_another_is_taken_over_by_the_human_or_once_stale_and_its_owner_hears_it()
-> Result<(), Box<dyn Error>> {
    let setting = project("takeover")?;
    for id in ["t-0001", "t-0002"] {
        seed(&setting, task(id, "", 2), "human")?;
    }
    perform(&ORIENT, &named(&setting, "b", NOW))?;
    claim(&setting, "t-0001", "b", 0, NOW + 2 * STALE_SECONDS)?;
    claim(&setting, "t-0002", "b", 0, NOW + 2 * STALE_SECONDS)?;
    let refused = first(act(&NEXT, &named(&setting, "a", NOW + 60), on("t-0001")));
    assert!(refused.is_some_and(|(code, message)| {
        code == Code::Refused && message.starts_with("t-0001 is held by b, claimed 1 min ago, no checkpoint yet")
    }));
    let human = act(&NEXT, &named(&setting, "human", NOW + 60), on("t-0001"))?;
    assert!(human.starts_with("claimed t-0001 with fence 2, taken over from b\n"));
    let stale = act(&NEXT, &named(&setting, "a", NOW + STALE_SECONDS), on("t-0002"))?;
    assert!(stale.starts_with("claimed t-0002 with fence 2, taken over from b\n"));
    let site = find(&setting.directory)?;
    let history = read(&site, |ledger| ledger.history("t-0002"))?;
    assert_eq!(
        history.last().map(|change| change.detail.as_str()),
        Some("took over from b")
    );
    let heard = perform(&ORIENT, &named(&setting, "b", NOW + STALE_SECONDS + 1))?;
    assert!(heard.contains("! t-0001 was taken over by human\n"), "{heard}");
    assert!(heard.contains("! t-0002 was taken over by a\n"), "{heard}");
    Ok(())
}

#[test]
fn an_area_without_ready_tasks_points_to_those_elsewhere_and_leaves_the_planning_lease() -> Result<(), Box<dyn Error>> {
    let setting = project("elsewhere")?;
    seed(&setting, Node::new("g-0001", Kind::Goal, "Tables load"), "human")?;
    seed(&setting, task("t-0001", "topic/subtopic", 2), "human")?;
    seed(&setting, task("t-0002", "topic", 2), "human")?;
    let call = named(&setting, "b", NOW);
    let nowhere = Arguments::default().with("area", "nowhere");
    let expected = "no task ready in area nowhere; 2 tasks ready elsewhere: hypha next lists them\n";
    assert!(act(&NEXT, &call, nowhere.clone())?.starts_with(expected));
    assert!(act(&NEXT, &call, nowhere.with("claim", true))?.starts_with(expected));
    let site = find(&setting.directory)?;
    assert_eq!(read(&site, |ledger| ledger.lease(PLAN))?, None);
    assert_eq!(stored(&setting, "t-0001")?.status, Status::Open);
    let inside = act(&NEXT, &call, Arguments::default().with("area", "topic/subtopic"))?;
    assert!(
        inside.starts_with("ready: 1 task, best first\nt-0001 p2 \"Parse tables\"\n"),
        "{inside}"
    );
    Ok(())
}

#[test]
fn a_claim_held_in_another_process_acting_as_you_is_taken_over_not_concluded() -> Result<(), Box<dyn Error>> {
    let setting = project("restarted")?;
    seed(&setting, task("t-0001", "", 2), "human")?;
    seed(&setting, task("t-0002", "", 2), "human")?;
    let before = named(&setting, "a", NOW).in_session(4, "unused");
    assert!(act(&NEXT, &before, claimed())?.starts_with("claimed t-0001 with fence 1\n"));
    let after = named(&setting, "a", NOW + 60).in_session(9, "unused");
    let held = act(&NEXT, &after, claimed())?;
    let expected = format!(
        "you hold t-0001 \"Parse tables\" · 59 min left · fence 1 · {PARTED}\nt-0001 is held by another process \
         acting as you: if it is gone, take it over with hypha next --task t-0001, or pass --task <id> to take a \
         second\n"
    );
    assert!(held.starts_with(&expected), "{held}");
    let oriented = perform(&ORIENT, &after)?;
    assert!(
        oriented.contains(&format!(
            "fence 1 · {PARTED}: if it is gone, hypha next --task t-0001 takes it over\n"
        )),
        "{oriented}"
    );
    let taken = act(&NEXT, &after, on("t-0001"))?;
    assert!(
        taken.starts_with("claimed t-0001 with fence 2, taken over from a\n"),
        "{taken}"
    );
    let again = act(&NEXT, &after, claimed())?;
    assert!(
        again.contains("conclude or release t-0001 first with hypha conclude"),
        "{again}"
    );
    Ok(())
}

#[test]
fn a_claim_whose_lease_ran_out_is_ready_once_the_grace_period_passed() -> Result<(), Box<dyn Error>> {
    let setting = project("grace")?;
    seed(&setting, task("t-0001", "", 2), "human")?;
    claim(&setting, "t-0001", "b", 0, NOW + 600)?;
    let within = act(
        &NEXT,
        &named(&setting, "a", NOW + 600 + GRACE_SECONDS - 1),
        Arguments::default(),
    )?;
    assert!(within.starts_with("nothing ready"), "{within}");
    let lapsed = NOW + 600 + GRACE_SECONDS;
    let listed = act(&NEXT, &named(&setting, "a", lapsed), Arguments::default())?;
    assert!(
        listed.contains("t-0001 p2 · claim of b expired 5 min ago \"Parse tables\"\n"),
        "{listed}"
    );
    let taken = act(&NEXT, &named(&setting, "a", lapsed), on("t-0001"))?;
    assert!(taken.starts_with("claimed t-0001 with fence 2, taken over from b\n"));
    Ok(())
}

#[test]
fn a_lapsed_claim_of_this_process_is_held_and_renewed_instead_of_a_second() -> Result<(), Box<dyn Error>> {
    let setting = project("revived")?;
    for id in ["t-0001", "t-0002", "t-0003"] {
        seed(&setting, task(id, "", 2), "human")?;
    }
    claim(&setting, "t-0001", "zed", 0, NOW + 600)?;
    claim(&setting, "t-0003", "kit", 5, NOW + 600)?;
    let later = NOW + 600 + GRACE_SECONDS + 4_000;
    let answer = act(&NEXT, &named(&setting, "zed", later), claimed())?;
    assert!(answer.starts_with("you hold t-0001 \"Parse tables\""), "{answer}");
    assert_eq!(stored(&setting, "t-0002")?.status, Status::Open);
    let renewed = stored(&setting, "t-0001")?.claim.map(|claim| claim.lease_until);
    assert_eq!(renewed, Some(later + CLI_LEASE_SECONDS));
    let other = act(&NEXT, &named(&setting, "kit", later), claimed())?;
    assert!(other.starts_with("claimed t-0002 with fence 1\n"), "{other}");
    let left = stored(&setting, "t-0003")?.claim.map(|claim| claim.lease_until);
    assert_eq!(left, Some(NOW + 600));
    Ok(())
}

#[test]
fn a_task_that_is_part_only_of_goals_that_are_met_or_dropped_is_neither_offered_nor_claimed()
-> Result<(), Box<dyn Error>> {
    let setting = project("moot-next")?;
    for (id, status) in [
        ("g-0001", Status::Met),
        ("g-0002", Status::Dropped),
        ("g-0003", Status::Open),
    ] {
        let goal = Node {
            status,
            ..Node::new(id, Kind::Goal, "Load tables")
        };
        seed(&setting, goal, "human")?;
    }
    for id in ["t-0001", "t-0002", "t-0003", "t-0004"] {
        seed(&setting, task(id, "", 2), "human")?;
    }
    let site = find(&setting.directory)?;
    write(&site, |ledger| {
        for (part, goal) in [
            ("t-0001", "g-0001"),
            ("t-0002", "g-0002"),
            ("t-0002", "g-0001"),
            ("t-0003", "g-0001"),
            ("t-0003", "g-0003"),
        ] {
            ledger.insert_link(&Link::new(part, Relation::PartOf, goal))?;
        }
        Ok(())
    })?;
    let listing = act(&NEXT, &named(&setting, "a", NOW), Arguments::default())?;
    assert!(
        listing.starts_with("ready: 2 tasks, best first\nt-0003 p2 \"Parse tables\"\nt-0004 p2 \"Parse tables\"\n"),
        "{listing}"
    );
    for agent in ["a", "b", "c"] {
        act(&NEXT, &named(&setting, agent, NOW), claimed())?;
    }
    assert_eq!(stored(&setting, "t-0003")?.status, Status::Claimed);
    assert_eq!(stored(&setting, "t-0004")?.status, Status::Claimed);
    assert_eq!(stored(&setting, "t-0001")?.status, Status::Open);
    assert_eq!(stored(&setting, "t-0002")?.status, Status::Open);
    Ok(())
}
