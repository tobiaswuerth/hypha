use std::error::Error;

use hypha_app::{Arguments, Edit, Order, keep, work};
use hypha_domain::answers::Code;
use hypha_store::{find, keep_role};

use super::{Act, order, worker};
use super::{driven, free, tables};
use crate::common::project;

fn edit() -> Edit {
    Edit {
        name: "work".to_owned(),
        model: "small".to_owned(),
        arguments: "--effort low --verbose".to_owned(),
        actions: "show, find, conclude".to_owned(),
        minutes: String::new(),
        prompt: "Do the task, then conclude.".to_owned(),
    }
}

fn modelled() -> Order {
    Order {
        command: ["agent", "--model", "{model}", "{arguments}", "--mcp", "{mcp}", "{file}"]
            .map(str::to_owned)
            .to_vec(),
        ..order("a")
    }
}

#[test]
fn the_file_of_a_role_shapes_the_prompt_the_arguments_the_model_and_the_tools_of_its_run() -> Result<(), Box<dyn Error>>
{
    let setting = project("fill-role")?;
    tables(&setting)?;
    keep(&setting.directory, &edit())?;
    driven(&setting, Arguments::default().with("model", "large"))?;
    let hand = worker(&setting, Act::Concludes);
    work(&setting, &modelled(), &hand)?;
    let argv = hand.argv.borrow().clone();
    let (head, tail) = argv.split_at_checked(6).ok_or("a short command")?;
    assert_eq!(head, ["agent", "--model", "small", "--effort", "low", "--verbose"]);
    let [mcp, tools, file] = tail else {
        return Err(format!("not three words: {tail:?}").into());
    };
    assert_eq!(mcp, "--mcp");
    assert!(tools.ends_with("a.json") && file.ends_with("a.md"), "{tail:?}");
    assert_eq!(
        hand.tools.borrow().as_str(),
        "{\"mcpServers\":{\"hypha\":{\"command\":\"/bin/hypha\",\"args\":[\"mcp\"],\"env\":{\"HYPHA_AGENT\":\"a\",\
         \"HYPHA_ROLE\":\"work\",\"HYPHA_RUN_END\":\"100300\"}}}}\n"
    );
    let brief = hand.brief.borrow().clone();
    assert!(brief.ends_with("\n\nDo the task, then conclude.\n"), "{brief}");
    assert!(!brief.contains("HOW TO END"), "{brief}");
    free(&setting, &hand)
}

#[test]
fn a_role_without_a_model_takes_the_model_of_the_project() -> Result<(), Box<dyn Error>> {
    let setting = project("fill-project")?;
    tables(&setting)?;
    driven(&setting, Arguments::default().with("model", "large"))?;
    let hand = worker(&setting, Act::Concludes);
    work(&setting, &modelled(), &hand)?;
    assert_eq!(
        hand.argv.borrow().get(..3),
        Some(["agent", "--model", "large"].map(str::to_owned).as_slice())
    );
    Ok(())
}

#[test]
fn a_command_that_names_a_model_nobody_gives_is_refused_before_anything_runs() -> Result<(), Box<dyn Error>> {
    let setting = project("fill-unmodelled")?;
    tables(&setting)?;
    let hand = worker(&setting, Act::Concludes);
    let failure = work(&setting, &modelled(), &hand)
        .err()
        .ok_or("worked without a model")?;
    assert_eq!(failure.code, Code::Missing);
    assert!(
        failure
            .message
            .starts_with("role plan: the command names {model}, and neither the role nor the project says"),
        "{}",
        failure.message
    );
    assert_eq!(*hand.argv.borrow(), Vec::<String>::new());
    free(&setting, &hand)
}

#[test]
fn a_run_may_call_only_the_agent_verbs_its_role_names() -> Result<(), Box<dyn Error>> {
    let setting = project("fill-barred")?;
    tables(&setting)?;
    let hand = worker(&setting, Act::Strays);
    work(&setting, &order("a"), &hand)?;
    assert_eq!(
        *hand.refused.borrow(),
        [
            "the work role cannot call hypha orient: this run may call show, find, add, conclude",
            "the work role cannot call hypha stop: this run may call show, find, add, conclude",
        ]
    );
    Ok(())
}

#[test]
fn a_role_file_that_cannot_be_read_stops_the_run_before_it_begins() -> Result<(), Box<dyn Error>> {
    let setting = project("fill-broken")?;
    tables(&setting)?;
    let site = find(&setting.directory)?;
    keep_role(&site, "work", "colour: red\n---\nDo it.\n")?;
    let hand = worker(&setting, Act::Concludes);
    let failure = work(&setting, &order("a"), &hand)
        .err()
        .ok_or("worked with a broken role")?;
    assert_eq!(failure.code, Code::Argument);
    assert!(
        failure.message.contains("the file of the work role"),
        "{}",
        failure.message
    );
    assert_eq!(*hand.argv.borrow(), Vec::<String>::new());
    free(&setting, &hand)
}
