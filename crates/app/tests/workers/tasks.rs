use std::error::Error;

use hypha_app::{begin, snapshot, work};
use hypha_domain::answers::Code;
use hypha_domain::kinds::Kind;
use hypha_domain::relations::Relation;
use hypha_domain::render::jobs::REMAINING;
use hypha_domain::states::TaskState;
use hypha_domain::statuses::Status;
use hypha_domain::values::{Link, Node};
use hypha_store::{find, read, write};

use super::{Act, LINGERS, PID, order, worker};
use super::{checkpoints, free, kept, tables, task};
use crate::common::{NOW, claim, project, seed};

fn again(name: &str) -> hypha_app::Order {
    hypha_app::Order {
        task: Some("t-0001".to_owned()),
        ..order(name)
    }
}

#[test]
fn a_worker_gets_the_best_ready_task_as_its_brief_and_its_conclusion_settles_it() -> Result<(), Box<dyn Error>> {
    let setting = project("job-concludes")?;
    tables(&setting)?;
    let hand = worker(&setting, Act::Concludes);
    assert_eq!(
        work(&setting, &order("a"), &hand)?,
        "a ended with exit code 0\na concluded t-0001\n"
    );
    let trace = hand.trace.borrow().display().to_string();
    assert_eq!(
        hand.said.borrow().as_slice(),
        [format!(
            "running a: agent --prompt {{brief}} {{file}} (hypha stop a ends it)\na works on t-0001 \"Parse \
             tables\"\nwhat its command writes is kept in {trace}\n"
        )]
    );
    assert_eq!(hand.role.borrow().as_str(), "work");
    let brief = hand.brief.borrow().clone();
    assert!(brief.starts_with("You are a. Hypha started you"), "{brief}");
    assert!(
        brief.contains("\n\nYOUR TASK\nclaimed t-0001 with fence 1\nt-0001 task claimed"),
        "{brief}"
    );
    assert!(brief.contains("\"Parse tables\""), "{brief}");
    assert!(brief.contains("HOW TO END\n"), "{brief}");
    assert!(!brief.contains("SINCE YOUR LAST CALL"), "{brief}");
    let argv = hand.argv.borrow().clone();
    assert_eq!(
        argv.get(..3),
        Some(["agent".to_owned(), "--prompt".to_owned(), brief].as_slice())
    );
    assert_eq!(task(&setting, "t-0001")?.status, Status::Done);
    free(&setting, &hand)
}

#[test]
fn a_run_that_ends_without_a_result_hands_its_task_back_with_a_checkpoint() -> Result<(), Box<dyn Error>> {
    let setting = project("job-leaves")?;
    tables(&setting)?;
    let hand = worker(&setting, Act::Leaves);
    assert_eq!(
        work(&setting, &order("a"), &hand)?,
        "a ended with exit code 1\na left t-0001 without a result: it is handed back with a checkpoint\n"
    );
    let left = task(&setting, "t-0001")?;
    assert_eq!((left.status, left.claim), (Status::Open, None));
    let notes: Vec<(String, String, String)> = checkpoints(&setting)?
        .into_iter()
        .map(|note| (note.agent, note.remaining, note.uncertain))
        .collect();
    assert_eq!(
        notes,
        [(
            "a".to_owned(),
            REMAINING.to_owned(),
            "the run ended before it concluded: a ended with exit code 1".to_owned()
        )]
    );
    free(&setting, &hand)
}

#[test]
fn an_agent_that_hands_its_task_back_itself_is_taken_at_its_word() -> Result<(), Box<dyn Error>> {
    let setting = project("job-releases")?;
    tables(&setting)?;
    let hand = worker(&setting, Act::Releases);
    assert_eq!(
        work(&setting, &order("a"), &hand)?,
        "a ended with exit code 0\na handed t-0001 back\n"
    );
    let remaining: Vec<String> = checkpoints(&setting)?.into_iter().map(|note| note.remaining).collect();
    assert_eq!(remaining, ["the header row"]);
    free(&setting, &hand)
}

#[test]
fn with_no_goal_and_no_task_no_command_starts() -> Result<(), Box<dyn Error>> {
    let setting = project("job-idle")?;
    let hand = worker(&setting, Act::Concludes);
    let answer = work(&setting, &order("a"), &hand)?;
    assert!(
        answer.starts_with("nothing for a to do\nnothing ready, and no goal yet: only the human sets goals: "),
        "{answer}"
    );
    assert_eq!(*hand.argv.borrow(), Vec::<String>::new());
    assert_eq!(*hand.said.borrow(), Vec::<String>::new());
    assert_eq!(kept(&setting, "")?, Vec::<[String; 4]>::new());
    free(&setting, &hand)
}

#[test]
fn a_named_task_is_worked_instead_of_the_best_one() -> Result<(), Box<dyn Error>> {
    let setting = project("job-named")?;
    tables(&setting)?;
    seed(&setting, Node::new("t-0002", Kind::Task, "Parse lists"), "human")?;
    let hand = worker(&setting, Act::Concludes);
    let wanted = hypha_app::Order {
        task: Some("t-0002".to_owned()),
        ..order("a")
    };
    assert_eq!(
        work(&setting, &wanted, &hand)?,
        "a ended with exit code 0\na concluded t-0002\n"
    );
    assert_eq!(task(&setting, "t-0001")?.status, Status::Open);
    Ok(())
}

#[test]
fn a_claim_that_an_earlier_run_left_is_taken_up_again() -> Result<(), Box<dyn Error>> {
    let setting = project("job-resumes")?;
    seed(&setting, Node::new("t-0002", Kind::Task, "Parse lists"), "human")?;
    tables(&setting)?;
    claim(&setting, "t-0001", "a", 0, NOW + 900)?;
    let hand = worker(&setting, Act::Concludes);
    assert_eq!(
        work(&setting, &order("a"), &hand)?,
        "a ended with exit code 0\na concluded t-0001\n"
    );
    let brief = hand.brief.borrow().clone();
    assert!(
        brief.contains("\n\nYOUR TASK\nyou hold t-0001 already, with fence 1\n"),
        "{brief}"
    );
    assert_eq!(task(&setting, "t-0002")?.status, Status::Open);
    Ok(())
}

#[test]
fn stop_ends_the_command_and_its_task_goes_back() -> Result<(), Box<dyn Error>> {
    let setting = project("job-stopped")?;
    tables(&setting)?;
    let hand = worker(&setting, Act::Waits);
    assert_eq!(
        work(&setting, &order("a"), &hand)?,
        "stopped a: hypha stop ended its command\na left t-0001 without a result: it is handed back with a \
         checkpoint\n"
    );
    assert!(hand.ended.get());
    assert_eq!(task(&setting, "t-0001")?.claim, None);
    free(&setting, &hand)
}

#[test]
fn a_command_that_runs_a_while_is_watched_and_its_claims_are_kept_alive() -> Result<(), Box<dyn Error>> {
    let setting = project("job-lingers")?;
    tables(&setting)?;
    let hand = worker(&setting, Act::Lingers);
    assert_eq!(
        work(&setting, &order("a"), &hand)?,
        "a ended with exit code 0\na left t-0001 without a result: it is handed back with a checkpoint\n"
    );
    assert_eq!(hand.clock.get(), NOW + i64::from(LINGERS) - 1);
    assert!(!hand.ended.get());
    free(&setting, &hand)
}

#[test]
fn the_pid_of_the_command_is_in_the_store_while_the_run_lives_and_gone_with_it() -> Result<(), Box<dyn Error>> {
    let setting = project("job-pid")?;
    tables(&setting)?;
    let hand = worker(&setting, Act::Lingers);
    work(&setting, &order("a"), &hand)?;
    assert_eq!(*hand.pids.borrow(), vec![PID; usize::try_from(LINGERS)?]);
    let site = find(&setting.directory)?;
    assert_eq!(read(&site, |ledger| ledger.run_pid("a", NOW))?, 0);
    Ok(())
}

#[test]
fn a_command_that_cannot_start_fails_once_its_task_is_handed_back() -> Result<(), Box<dyn Error>> {
    let setting = project("job-absent")?;
    tables(&setting)?;
    let hand = worker(&setting, Act::Absent);
    let failure = work(&setting, &order("a"), &hand)
        .err()
        .ok_or("worked with a command that did not start")?;
    assert_eq!(failure.code, Code::Protocol);
    assert!(
        failure
            .message
            .starts_with("the command did not start or could not be watched: no such program"),
        "{}",
        failure.message
    );
    assert_eq!(task(&setting, "t-0001")?.claim, None);
    let uncertain: Vec<String> = checkpoints(&setting)?.into_iter().map(|note| note.uncertain).collect();
    assert_eq!(
        uncertain,
        [
            "the run ended before it concluded: the command did not start or could not be watched: no such program: \
             check that it is installed and on PATH"
        ]
    );
    free(&setting, &hand)
}

#[test]
fn a_run_is_refused_before_it_claims_when_its_command_or_its_name_cannot_serve() -> Result<(), Box<dyn Error>> {
    let setting = project("job-refused")?;
    tables(&setting)?;
    let hand = worker(&setting, Act::Concludes);
    let unbriefed = hypha_app::Order {
        command: vec!["agent".to_owned()],
        ..order("a")
    };
    let unbriefed = work(&setting, &unbriefed, &hand)
        .err()
        .ok_or("worked without a brief")?;
    assert_eq!(unbriefed.code, Code::Argument);
    assert!(
        unbriefed
            .message
            .starts_with("the command has no place for the brief: ")
    );
    let unnamed = work(&setting, &order("a/b"), &hand)
        .err()
        .ok_or("worked under a name that is no file name")?;
    assert_eq!(unnamed.code, Code::Argument);
    begin(&setting, "a", "agent", NOW)?;
    let twice = work(&setting, &order("a"), &hand)
        .err()
        .ok_or("worked twice under one name")?;
    assert_eq!(twice.code, Code::Exists);
    assert_eq!(task(&setting, "t-0001")?.claim, None);
    assert_eq!(*hand.argv.borrow(), Vec::<String>::new());
    Ok(())
}

#[test]
fn a_task_that_cannot_be_claimed_fails_the_run_and_frees_its_name() -> Result<(), Box<dyn Error>> {
    let setting = project("job-unknown")?;
    let hand = worker(&setting, Act::Concludes);
    let wanted = hypha_app::Order {
        task: Some("t-9999".to_owned()),
        ..order("a")
    };
    let failure = work(&setting, &wanted, &hand)
        .err()
        .ok_or("worked on a task that does not exist")?;
    assert_eq!(failure.code, Code::Missing);
    free(&setting, &hand)
}

#[test]
fn every_run_is_kept_with_its_profile_how_it_ended_and_what_it_yielded() -> Result<(), Box<dyn Error>> {
    let setting = project("job-ledger")?;
    tables(&setting)?;
    work(&setting, &order("a"), &worker(&setting, Act::Leaves))?;
    work(&setting, &again("b"), &worker(&setting, Act::Concludes))?;
    assert_eq!(
        kept(&setting, "t-0001")?,
        [
            ["a", "work", "a ended with exit code 1", "nothing"].map(str::to_owned),
            ["b", "work", "b ended with exit code 0", "concluded"].map(str::to_owned),
        ]
    );
    Ok(())
}

fn nodes_of(setting: &hypha_app::Setting) -> Result<Vec<(Kind, String)>, Box<dyn Error>> {
    let seen = snapshot(&setting.directory, NOW)?;
    Ok(seen.nodes.into_iter().map(|node| (node.kind, node.id)).collect())
}

#[test]
fn a_task_left_without_a_result_twice_is_stuck_and_asks_nobody_and_no_worker_gets_it() -> Result<(), Box<dyn Error>> {
    let setting = project("job-stuck")?;
    tables(&setting)?;
    let before = nodes_of(&setting)?;
    let first = work(&setting, &order("a"), &worker(&setting, Act::Leaves))?;
    assert!(!first.contains("waits on"), "{first}");
    assert_eq!(stuck_runs(&setting)?, None);
    let second = work(&setting, &again("a"), &worker(&setting, Act::Leaves))?;
    assert!(!second.contains("waits on") && !second.contains("asks you"), "{second}");
    assert_eq!(nodes_of(&setting)?, before, "no goal and no question was added");
    assert_eq!(stuck_runs(&setting)?, Some(2));
    let third = work(&setting, &order("a"), &worker(&setting, Act::Concludes))?;
    assert!(
        third.starts_with(
            "nothing for a to do
"
        ),
        "{third}"
    );
    assert_eq!(task(&setting, "t-0001")?.status, Status::Open);
    Ok(())
}

#[test]
fn a_task_handed_back_twice_is_stuck_with_what_its_agents_left_for_the_planner() -> Result<(), Box<dyn Error>> {
    let setting = project("job-returned")?;
    tables(&setting)?;
    seed(&setting, Node::new("g-0001", Kind::Goal, "Tables load"), "human")?;
    let site = find(&setting.directory)?;
    write(&site, |ledger| {
        ledger.insert_link(&Link::new("t-0001", Relation::PartOf, "g-0001"))
    })?;
    work(&setting, &again("a"), &worker(&setting, Act::Releases))?;
    work(&setting, &again("b"), &worker(&setting, Act::Releases))?;
    assert_eq!(stuck_runs(&setting)?, Some(2));
    let hand = worker(&setting, Act::Mute);
    work(&setting, &order("c"), &hand)?;
    assert_eq!(hand.role.borrow().as_str(), "plan");
    let brief = hand.brief.borrow().clone();
    assert!(
        brief.contains("STUCK")
            && brief
                .contains("t-0001 \"Parse tables\" · 2 runs without a result · a: the header row · b: the header row"),
        "{brief}"
    );
    assert!(!brief.contains("UNFINISHED  t-0001"), "{brief}");
    Ok(())
}

fn stuck_runs(setting: &hypha_app::Setting) -> Result<Option<usize>, Box<dyn Error>> {
    let seen = snapshot(&setting.directory, NOW)?;
    Ok(match seen.states.get("t-0001") {
        Some(TaskState::Stuck(runs)) => Some(*runs),
        _ => None,
    })
}
