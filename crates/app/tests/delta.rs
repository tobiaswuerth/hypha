mod common;

use std::error::Error;

use common::{NOW, claim, named, project, seed};
use hypha_app::{Arguments, Call, HINT, MCP_LEASE_SECONDS, ORIENT, Setting, perform};
use hypha_domain::answers::Code;
use hypha_domain::kinds::Kind;
use hypha_domain::render::delta::MOST_DELTA;
use hypha_domain::statuses::Status;
use hypha_domain::values::{Node, Operation};
use hypha_store::{find, read};

const SINCE: &str = "SINCE YOUR LAST CALL  ";

fn since(setting: &Setting, agent: &str, now: i64, session: u64) -> Result<String, Box<dyn Error>> {
    let call = named(setting, agent, now).in_session(session, "unused");
    let answer = perform(&ORIENT, &call)?;
    let (_, after) = answer.split_once(SINCE).ok_or("no news in the answer")?;
    let (news, _) = after.split_once("\nOTHERS").unwrap_or((after, ""));
    let (news, _) = news.split_once("\nREADY").unwrap_or((news, ""));
    Ok(news.to_owned())
}

fn hinted(setting: &Setting, text: &str, to: &str) -> Result<(String, String), Box<dyn Error>> {
    let arguments = Arguments::default().with("text", text).with("to", to);
    let answer = perform(&HINT, &Call::new(setting.clone(), NOW, 7, arguments))?;
    let id = answer
        .strip_prefix("sent ")
        .and_then(|rest| rest.split_whitespace().next())
        .ok_or("no id in the answer")?;
    Ok((id.to_owned(), answer.clone()))
}

#[test]
fn a_change_between_two_calls_reaches_each_other_agent_once() -> Result<(), Box<dyn Error>> {
    let setting = project("between")?;
    let first = since(&setting, "a", NOW, 0)?;
    assert_eq!(first, "first call of a: what others change from now on shows here");
    since(&setting, "b", NOW, 0)?;
    seed(&setting, Node::new("t-0001", Kind::Task, "Parse tables"), "b")?;
    let told = "+ 1 task by b\n                      + t-0001 task open \"Parse tables\"";
    assert_eq!(since(&setting, "a", NOW + 1, 0)?, told);
    assert_eq!(since(&setting, "a", NOW + 2, 0)?, "nothing new");
    assert_eq!(since(&setting, "b", NOW + 3, 0)?, "nothing new");
    Ok(())
}

#[test]
fn hints_written_before_the_first_call_arrive_once_and_are_acknowledged() -> Result<(), Box<dyn Error>> {
    let setting = project("hinted")?;
    since(&setting, "human", NOW, 0)?;
    let (id, sent) = hinted(&setting, "Look at the parser first", "a")?;
    let waiting = format!(
        "\n! a has not called yet: it gets {id} when it first calls, or hypha update {id} --to <name> sends it to \
         one of all, human\n"
    );
    assert!(sent.ends_with(&waiting), "{sent}");
    let heard = since(&setting, "a", NOW + 1, 0)?;
    assert_eq!(
        heard,
        format!(
            "first call of a: what others change from now on shows here\n                      ! {id} hint from \
             human: \"Look at the parser first\""
        )
    );
    assert_eq!(since(&setting, "a", NOW + 2, 0)?, "nothing new");
    let site = find(&setting.directory)?;
    let acknowledged = read(&site, |ledger| ledger.node(&id))?.ok_or("the hint is gone")?;
    assert_eq!(acknowledged.status, Status::Acknowledged);
    let history = read(&site, |ledger| ledger.history(&id))?;
    let last = history.last().ok_or("no history")?;
    assert_eq!(
        (last.operation, last.actor.as_str(), last.detail.as_str()),
        (Operation::Status, "a", "active -> acknowledged")
    );
    let delivered = since(&setting, "human", NOW + 3, 0)?;
    assert_eq!(delivered, format!("! {id} moved by a: active -> acknowledged"));
    Ok(())
}

#[test]
fn no_agent_acts_as_all_and_takes_the_hints_meant_for_every_agent() -> Result<(), Box<dyn Error>> {
    let setting = project("everyone")?;
    let (id, _) = hinted(&setting, "Read the spec first", "all")?;
    let refused = perform(&ORIENT, &named(&setting, "all", NOW + 1)).err();
    assert_eq!(
        refused.map(|failure| (failure.code, failure.message)),
        Some((
            Code::Argument,
            "all is reserved for hints to every agent: set HYPHA_AGENT to another name".to_owned()
        ))
    );
    let site = find(&setting.directory)?;
    assert_eq!(read(&site, |ledger| ledger.agent("all"))?, None);
    let hint = read(&site, |ledger| ledger.node(&id))?.ok_or("the hint is gone")?;
    assert_eq!(hint.status, Status::Active);
    Ok(())
}

#[test]
fn hints_that_orient_lists_past_its_news_are_acknowledged_too() -> Result<(), Box<dyn Error>> {
    let setting = project("overflow")?;
    since(&setting, "a", NOW, 0)?;
    let mut ids = Vec::new();
    for place in 1..=MOST_DELTA + 1 {
        let arguments = Arguments::default()
            .with("text", format!("Look at area number {place}"))
            .with("to", "a");
        let call = Call::new(setting.clone(), NOW, 100 + u64::try_from(place)?, arguments);
        let answer = perform(&HINT, &call)?;
        let id = answer
            .strip_prefix("sent ")
            .and_then(|rest| rest.split_whitespace().next())
            .ok_or("no id in the answer")?;
        ids.push(id.to_owned());
    }
    let answer = perform(&ORIENT, &named(&setting, "a", NOW + 1))?;
    let listed: Vec<&String> = ids
        .iter()
        .filter(|id| answer.contains(&format!("HINTS      {id} ")))
        .collect();
    assert_eq!(listed.len(), 1, "{answer}");
    let site = find(&setting.directory)?;
    for id in &ids {
        let hint = read(&site, |ledger| ledger.node(id))?.ok_or("the hint is gone")?;
        assert_eq!(hint.status, Status::Acknowledged, "{id}");
    }
    assert_eq!(since(&setting, "a", NOW + 2, 0)?, "nothing new");
    Ok(())
}

#[test]
fn another_process_under_the_same_name_is_told_while_both_are_recent() -> Result<(), Box<dyn Error>> {
    let setting = project("crowded")?;
    since(&setting, "a", NOW, 5)?;
    let warned = since(&setting, "a", NOW + 60, 6)?;
    assert_eq!(
        warned,
        "! another process also acts as a: give each agent its own HYPHA_AGENT"
    );
    assert_eq!(since(&setting, "a", NOW + 120, 6)?, "nothing new");
    let later = NOW + 120 + MCP_LEASE_SECONDS;
    assert_eq!(since(&setting, "a", later, 5)?, "nothing new");
    Ok(())
}

#[test]
fn each_call_renews_the_claims_of_its_own_session() -> Result<(), Box<dyn Error>> {
    let setting = project("renewing")?;
    for id in ["t-0001", "t-0002"] {
        seed(&setting, Node::new(id, Kind::Task, "Parse tables"), "human")?;
    }
    claim(&setting, "t-0001", "a", 5, NOW + 100)?;
    claim(&setting, "t-0002", "a", 6, NOW + 100)?;
    since(&setting, "a", NOW + 10, 5)?;
    let site = find(&setting.directory)?;
    let claims = read(&site, |ledger| ledger.claims("a"))?;
    let leases: Vec<i64> = claims
        .iter()
        .filter_map(|task| task.claim.as_ref())
        .map(|claim| claim.lease_until)
        .collect();
    assert_eq!(leases, [NOW + 10 + setting.lease, NOW + 100]);
    Ok(())
}
