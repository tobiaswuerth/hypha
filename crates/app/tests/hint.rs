mod acts;
mod common;

use std::error::Error;

use acts::{act, added, stored};
use common::{NOW, claim, named, project, seed};
use hypha_app::{Arguments, Call, HINT, ORIENT, Setting, perform};
use hypha_domain::answers::Code;
use hypha_domain::ids::mint;
use hypha_domain::kinds::Kind;
use hypha_domain::relations::Relation;
use hypha_domain::values::{EVERYONE, Node, Operation};
use hypha_store::{find, read};

fn human(setting: &Setting) -> Call {
    Call::new(setting.clone(), NOW, 9, Arguments::default())
}

fn said(text: &str) -> Arguments {
    Arguments::default().with("text", text)
}

#[test]
fn a_hint_takes_its_first_line_as_title_and_goes_to_all_unless_told() -> Result<(), Box<dyn Error>> {
    let setting = project("hinting")?;
    let answer = act(
        &HINT,
        &human(&setting),
        said("Look at the parser first\nIt breaks on merged cells."),
    )?;
    let id = mint(Kind::Hint, 9, 0, 0)?;
    assert_eq!(
        answer,
        format!("sent {id} hint active v1 p2 \"Look at the parser first\"\nto all\n")
    );
    let hint = stored(&setting, &id)?;
    assert_eq!(
        (hint.body.as_str(), hint.recipient.as_str(), hint.author.as_str()),
        ("It breaks on merged cells.", EVERYONE, "human")
    );
    let site = find(&setting.directory)?;
    let history = read(&site, |ledger| ledger.history(&id))?;
    assert_eq!(history.first().map(|change| change.operation), Some(Operation::Hint));
    Ok(())
}

#[test]
fn a_hint_on_a_claimed_task_goes_to_its_owner_who_hears_it() -> Result<(), Box<dyn Error>> {
    let setting = project("owner")?;
    seed(&setting, Node::new("t-0001", Kind::Task, "Parse tables"), "human")?;
    claim(&setting, "t-0001", "b", 0, NOW + 600)?;
    perform(&ORIENT, &named(&setting, "b", NOW))?;
    let answer = act(&HINT, &human(&setting), said("Check the footers").with("on", "t-0001"))?;
    assert!(answer.ends_with("\nto b\nlinked     relates t-0001 (on)\n"));
    let id = mint(Kind::Hint, 9, 0, 0)?;
    let site = find(&setting.directory)?;
    let links = read(&site, |ledger| ledger.links(&id))?;
    let made: Vec<(Relation, &str, &str)> = links
        .iter()
        .map(|(link, _)| (link.relation, link.target.as_str(), link.label.as_str()))
        .collect();
    assert_eq!(made, [(Relation::Relates, "t-0001", "on")]);
    let heard = perform(&ORIENT, &named(&setting, "b", NOW + 60))?;
    assert!(heard.contains(&format!("! {id} hint from human: \"Check the footers\"")));
    Ok(())
}

#[test]
fn a_hint_on_an_open_task_goes_to_all_and_a_named_recipient_wins() -> Result<(), Box<dyn Error>> {
    let setting = project("recipient")?;
    let criterion = Arguments::default().with("criterion", "tables parse");
    let task = added(&named(&setting, "a", NOW), "task", "Parse tables", criterion)?;
    let open = act(&HINT, &human(&setting), said("Start here").with("on", task.as_str()))?;
    assert!(open.contains("\nto all\n"));
    let call = Call {
        entropy: 10,
        ..human(&setting)
    };
    let told = act(
        &HINT,
        &call,
        said("Start there").with("on", task.as_str()).with("to", "a"),
    )?;
    assert!(told.contains("\nto a\n"));
    Ok(())
}

#[test]
fn a_hint_to_no_name_on_a_missing_node_or_without_text_is_refused() -> Result<(), Box<dyn Error>> {
    let setting = project("refusing")?;
    let call = human(&setting);
    let refusals = [
        said("Look").with("to", "two words"),
        said("Look").with("on", "t-zzzz"),
        said("  \n "),
    ]
    .map(|arguments| act(&HINT, &call, arguments).err().map(|failure| failure.code));
    assert_eq!(
        refusals,
        [Some(Code::Argument), Some(Code::Missing), Some(Code::Argument)]
    );
    Ok(())
}
