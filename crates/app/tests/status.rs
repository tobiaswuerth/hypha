mod acts;
mod common;

use std::error::Error;

use acts::{act, added, stored};
use common::{NOW, claim, named, project, seed};
use hypha_app::{Arguments, CHECKPOINT, Call, HINT, NEXT, ORIENT, POLICY, STATUS, Setting, UPDATE, perform};

use hypha_domain::kinds::Kind;
use hypha_domain::planning::PLAN;
use hypha_domain::relations::Relation;
use hypha_domain::statuses::Status;
use hypha_domain::values::{Lease, Link, Node};
use hypha_store::{find, write};

const IDLE_SECONDS: i64 = 86_400;

fn human(setting: &Setting, now: i64, arguments: Arguments) -> Call {
    Call::new(setting.clone(), now, 5, arguments)
}

fn hinted(setting: &Setting, text: &str, to: &str) -> Result<String, Box<dyn Error>> {
    let answer = perform(
        &HINT,
        &human(setting, NOW, Arguments::default().with("text", text).with("to", to)),
    )?;
    let id = answer
        .strip_prefix("sent ")
        .and_then(|rest| rest.split_whitespace().next())
        .ok_or("no id in the answer")?;
    Ok(id.to_owned())
}

#[test]
fn status_shows_the_human_who_works_on_what_what_is_ready_blocked_needed_and_hinted() -> Result<(), Box<dyn Error>> {
    let setting = project("watching")?;
    perform(&ORIENT, &named(&setting, "d", NOW - 2 * IDLE_SECONDS))?;
    for agent in ["a", "c"] {
        perform(&ORIENT, &named(&setting, agent, NOW))?;
    }
    let nodes = [
        Node::new("t-0001", Kind::Task, "Parse tables"),
        Node::new("t-0002", Kind::Task, "Merge cells"),
        Node::new("t-0003", Kind::Task, "Load the warehouse"),
        Node::new("t-0004", Kind::Task, "Load fonts"),
    ];
    for node in nodes {
        seed(&setting, node, "b")?;
    }
    let site = find(&setting.directory)?;
    write(&site, |ledger| {
        ledger.insert_link(&Link::new("t-0002", Relation::Blocks, "t-0003"))
    })?;
    claim(&setting, "t-0004", "c", 0, NOW + 600)?;
    let call = named(&setting, "a", NOW);
    let to_you = Arguments::default().with("to", "human");
    let question = added(&call, "question", "Which parser?", to_you)?;
    act(&NEXT, &call, Arguments::default().with("task", "t-0001"))?;
    act(
        &CHECKPOINT,
        &call,
        Arguments::default().with("done", "parsed the header"),
    )?;
    let delivered = hinted(&setting, "Look at the parser first", "a")?;
    let waiting = hinted(&setting, "Keep answers short", "c")?;
    let everyone = hinted(&setting, "Commit often", "all")?;
    let gone = hinted(&setting, "Old advice", "c")?;
    let expire = Arguments::default().with("id", gone.as_str()).with("status", "expired");
    perform(&UPDATE, &human(&setting, NOW, expire))?;
    perform(&ORIENT, &named(&setting, "a", NOW + 120))?;
    let plan = Lease {
        name: PLAN.to_owned(),
        owner: "c".to_owned(),
        until: NOW + 600,
        seq: 1,
    };
    write(&site, |ledger| ledger.take_lease(&plan, NOW))?;
    let text = perform(&STATUS, &human(&setting, NOW + 180, Arguments::default()))?;
    let expected = [
        "AGENTS     a on t-0001 \"Parse tables\" · checkpoint 3 min ago · 59 min left · last call 1 min ago\n\
         \x20          c on t-0004 \"Load fonts\" · no checkpoint · 7 min left · last call 3 min ago\n\
         \x20          1 more agent quiet for a day or more\n"
            .to_owned(),
        "PLANNING   c plans what comes next (7 min left)\n".to_owned(),
        "READY      1 task, best first\n           t-0002 p2 · unblocks 1 \"Merge cells\"\n".to_owned(),
        "BLOCKED    t-0003 \"Load the warehouse\" waits on t-0002\n".to_owned(),
        format!(
            "NEEDS YOU  {question} \"Which parser?\" asked by a: hypha add decision \"<answer>\" --link \
             answers:{question}\n"
        ),
        format!(
            "HINTS      {everyone} to all: every agent sees it in orient\n           {waiting} to c: not yet\n    \
             \x20      {delivered} to a: delivered 1 min ago\n"
        ),
        "SINCE YOUR LAST CALL  first call of human".to_owned(),
    ];
    for part in &expected {
        assert!(text.contains(part.as_str()), "{part} in {text}");
    }
    assert!(!text.contains(&gone), "{text}");
    assert!(!text.contains("human · no claim"), "{text}");
    let quiet = perform(&STATUS, &human(&setting, NOW + 240, Arguments::default()))?;
    assert!(quiet.ends_with("SINCE YOUR LAST CALL  nothing new\n"), "{quiet}");
    assert_eq!(stored(&setting, &delivered)?.status, Status::Acknowledged);
    assert_eq!(stored(&setting, &waiting)?.status, Status::Active);
    Ok(())
}

#[test]
fn an_agent_is_left_out_of_status_once_it_was_quiet_for_as_long_as_the_policy_says() -> Result<(), Box<dyn Error>> {
    let setting = project("quiet-policy")?;
    perform(&ORIENT, &named(&setting, "d", NOW))?;
    let later = NOW + 7_200;
    let listed = perform(&STATUS, &human(&setting, later, Arguments::default()))?;
    assert!(listed.contains("d · no claim"), "{listed}");
    let shorter = Arguments::default().with("set", vec!["idle_seconds=3600".to_owned()]);
    perform(&POLICY, &human(&setting, later, shorter))?;
    let after = perform(&STATUS, &human(&setting, later, Arguments::default()))?;
    assert!(!after.contains("d · no claim"), "{after}");
    Ok(())
}

#[test]
fn status_gives_the_human_commands_that_the_human_may_run() -> Result<(), Box<dyn Error>> {
    let setting = project("needing-the-human")?;
    for id in ["t-0001", "t-0002"] {
        seed(&setting, Node::new(id, Kind::Task, "Parse tables"), "human")?;
    }
    claim(&setting, "t-0001", "e", 0, NOW + IDLE_SECONDS + 3_600)?;
    let later = NOW + IDLE_SECONDS;
    let looked = perform(&STATUS, &human(&setting, later, Arguments::default()))?;
    let stale = "e on t-0001, no checkpoint for 1 d: hypha update t-0001 --status open\n";
    let idle = "t-0002 task open \"Parse tables\" · untouched for 1 d: HYPHA_AGENT=human hypha next --task t-0002\n";
    assert!(looked.contains(stale) && looked.contains(idle), "{looked}");
    let freed = Arguments::default().with("id", "t-0001").with("status", "open");
    perform(&UPDATE, &human(&setting, later, freed))?;
    assert_eq!(stored(&setting, "t-0001")?.status, Status::Open);
    let taken = named(&setting, "human", later);
    let claimed = act(&NEXT, &taken, Arguments::default().with("task", "t-0002"))?;
    assert!(claimed.starts_with("claimed t-0002 with fence 1\n"), "{claimed}");
    Ok(())
}

#[test]
fn status_lists_the_callers_own_claims_among_the_agents() -> Result<(), Box<dyn Error>> {
    let setting = project("holding")?;
    seed(&setting, Node::new("t-0001", Kind::Task, "Parse tables"), "b")?;
    act(
        &NEXT,
        &named(&setting, "human", NOW),
        Arguments::default().with("claim", true),
    )?;
    let text = perform(&STATUS, &human(&setting, NOW + 60, Arguments::default()))?;
    let held = "AGENTS     human on t-0001 \"Parse tables\" · no checkpoint · 1 h left · last call just now\n";
    assert!(text.contains(held), "{text}");
    Ok(())
}
