use std::error::Error;

use hypha_app::{Arguments, Order, work};
use hypha_domain::answers::Code;

use super::{Act, order, worker};
use super::{driven, free, tables, task};
use crate::common::project;

fn unset() -> Order {
    Order {
        command: Vec::new(),
        ..order("a")
    }
}

#[test]
fn without_a_command_of_its_own_a_run_takes_the_command_of_the_project() -> Result<(), Box<dyn Error>> {
    let setting = project("command-project")?;
    tables(&setting)?;
    driven(
        &setting,
        Arguments::default().with("command", "agent --prompt {brief} \"{file}\""),
    )?;
    let hand = worker(&setting, Act::Concludes);
    work(&setting, &unset(), &hand)?;
    let argv = hand.argv.borrow().clone();
    assert_eq!(argv.first().map(String::as_str), Some("agent"));
    assert_eq!(argv.len(), 4);
    assert!(
        hand.said
            .borrow()
            .concat()
            .starts_with("running a: agent --prompt {brief} \"{file}\" ")
    );
    assert_eq!(task(&setting, "t-0001")?.status, hypha_domain::statuses::Status::Done);
    free(&setting, &hand)
}

#[test]
fn the_command_of_an_order_replaces_the_command_of_the_project() -> Result<(), Box<dyn Error>> {
    let setting = project("command-order")?;
    tables(&setting)?;
    driven(&setting, Arguments::default().with("command", "other {brief}"))?;
    let hand = worker(&setting, Act::Concludes);
    work(&setting, &order("a"), &hand)?;
    assert_eq!(hand.argv.borrow().first().map(String::as_str), Some("agent"));
    Ok(())
}

#[test]
fn with_no_command_in_the_order_or_the_project_nothing_starts() -> Result<(), Box<dyn Error>> {
    let setting = project("command-none")?;
    tables(&setting)?;
    let hand = worker(&setting, Act::Concludes);
    let failure = work(&setting, &unset(), &hand)
        .err()
        .ok_or("worked without a command")?;
    assert_eq!(failure.code, Code::Missing);
    assert!(
        failure.message.starts_with("no command starts an agent yet: "),
        "{}",
        failure.message
    );
    assert_eq!(task(&setting, "t-0001")?.claim, None);
    free(&setting, &hand)
}
