mod acts;
mod common;

use std::error::Error;

use acts::{added, stored};
use common::{NOW, claim, named, project, seed};
use hypha_app::{Arguments, CONCLUDE, Call, Context, NEXT, ORIENT, Setting, Verb};
use hypha_domain::jobs::Yield;
use hypha_domain::kinds::Kind;
use hypha_domain::profiles::WORK;
use hypha_domain::statuses::Status;
use hypha_domain::values::{HUMAN, Job, Node};
use hypha_store::{find, write};

const SMALL: usize = 6;
const LARGE: usize = 60;

fn grown(name: &str, tasks: usize) -> Result<(Setting, String), Box<dyn Error>> {
    let setting = project(name)?;
    let human = Call::new(setting.clone(), NOW, 1, Arguments::default());
    let goal = added(
        &human,
        "goal",
        "Every task is done",
        Arguments::default().with("criterion", "no task is open"),
    )?;
    let site = find(&setting.directory)?;
    let mut held = String::new();
    for number in 0..tasks {
        let more = Arguments::default()
            .with("parent", goal.as_str())
            .with("criterion", "it is done")
            .with("distinct", true);
        let adding = Call::new(setting.clone(), NOW, u64::try_from(number)? + 2, Arguments::default());
        let task = added(&adding, "task", &format!("Task {number}"), more)?;
        held.clone_from(&task);
        if number % 3 == 0 {
            write(&site, |ledger| {
                let started = Job::new(&format!("run-{number}"), WORK.name, &task, NOW);
                let n = ledger.start_job(&started)?;
                let ended = Job {
                    n,
                    ended_at: NOW,
                    ending: "it gave up".to_owned(),
                    result: Yield::Nothing.name().to_owned(),
                    ..started
                };
                ledger.end_job(&ended)
            })?;
            let noting = Call::new(
                setting.clone(),
                NOW,
                u64::try_from(number)? + 1_000,
                Arguments::default(),
            );
            let from = Arguments::default()
                .with("from", vec![task.clone()])
                .with("distinct", true);
            added(&noting, "finding", &format!("Task {number} gave up"), from)?;
            let verified = Node {
                status: Status::Verified,
                ..Node::new(&format!("f-v{number:03}"), Kind::Finding, "The samples are complete")
            };
            seed(&setting, verified, HUMAN)?;
        }
    }
    claim(&setting, &held, "birch", 7, NOW + 600)?;
    seed(
        &setting,
        Node::new("q-0001", Kind::Question, "Which samples count?"),
        HUMAN,
    )?;
    Ok((setting, held))
}

fn statements(setting: &Setting, verb: &Verb, arguments: Arguments) -> Result<usize, Box<dyn Error>> {
    let site = find(&setting.directory)?;
    let call = Call {
        arguments,
        ..named(setting, "ash", NOW)
    };
    let context = Context {
        call: &call,
        site: &site,
        delta: None,
    };
    let counted = write(&site, |ledger| {
        let before = ledger.statements();
        (verb.run)(ledger, &context)?;
        Ok(ledger.statements() - before)
    })?;
    Ok(counted)
}

fn rounds(name: &str, tasks: usize) -> Result<[usize; 3], Box<dyn Error>> {
    let (setting, held) = grown(name, tasks)?;
    let oriented = statements(&setting, &ORIENT, Arguments::default())?;
    let claimed = statements(&setting, &NEXT, Arguments::default().with("claim", true))?;
    let concluded = statements(
        &setting,
        &CONCLUDE,
        Arguments::default().with("nothing", "the samples were empty"),
    )?;
    let owner = stored(&setting, &held)?.claim.map(|taken| taken.owner);
    assert_eq!(owner.as_deref(), Some("birch"));
    Ok([oriented, claimed, concluded])
}

#[test]
fn orienting_claiming_and_concluding_read_the_store_as_often_in_a_large_project_as_in_a_small_one()
-> Result<(), Box<dyn Error>> {
    let small = rounds("costs-small", SMALL)?;
    let large = rounds("costs-large", LARGE)?;
    assert_eq!(large, small);
    Ok(())
}
