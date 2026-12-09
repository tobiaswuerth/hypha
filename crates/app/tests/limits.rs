mod acts;
mod common;

use std::error::Error;

use acts::{act, added, stored};
use common::{NOW, claim, named, project, seed};
use hypha_app::{ADD, Arguments, CHECKPOINT, HINT, UPDATE};
use hypha_domain::answers::{Code, Failure};
use hypha_domain::kinds::Kind;
use hypha_domain::values::Node;

fn titled(kind: &str, title: &str) -> Arguments {
    Arguments::default().with("kind", kind).with("title", title)
}

fn told(failure: Option<Failure>) -> Option<(Code, String)> {
    failure.map(|failure| {
        let first = failure.message.lines().next().unwrap_or_default().to_owned();
        (failure.code, first)
    })
}

#[test]
fn a_goal_or_a_task_without_a_criterion_is_refused() -> Result<(), Box<dyn Error>> {
    let setting = project("criterionless")?;
    let call = named(&setting, "a", NOW);
    let goal = act(&ADD, &call, titled("goal", "Imports run fast")).err();
    assert_eq!(
        told(goal),
        Some((
            Code::Argument,
            "a goal needs --criterion: how anyone can tell it is met, like \"a 10k-row import takes under 2 s\""
                .to_owned()
        ))
    );
    let task = act(&ADD, &call, titled("task", "Profile the importer")).err();
    assert_eq!(
        told(task),
        Some((
            Code::Argument,
            "a task needs --criterion: how anyone can tell it is done, like \"the import test passes\"".to_owned()
        ))
    );
    let question = added(&call, "question", "Which profiler?", Arguments::default())?;
    assert_eq!(stored(&setting, &question)?.criterion, "");
    Ok(())
}

#[test]
fn a_body_past_the_limit_is_refused_with_where_the_rest_goes() -> Result<(), Box<dyn Error>> {
    let setting = project("wordy")?;
    let call = named(&setting, "a", NOW);
    let wordy = titled("finding", "Inserts take most of the time").with("body", "x".repeat(1_300));
    assert_eq!(
        told(act(&ADD, &call, wordy).err()),
        Some((
            Code::Argument,
            "the body has 1300 characters, more than 1200: keep its gist here and put the rest in a file you name \
             with --refs"
                .to_owned()
        ))
    );
    let goal = added(
        &named(&setting, "human", NOW),
        "goal",
        "Imports run fast",
        Arguments::default().with("criterion", "a 10k-row import takes under 2 s"),
    )?;
    let edit = Arguments::default()
        .with("id", goal.as_str())
        .with("version", 1_i64)
        .with("body", "y".repeat(1_201));
    assert!(act(&UPDATE, &call, edit).is_err_and(|failure| failure.message.starts_with("the body has 1201")));
    let cleared = Arguments::default()
        .with("id", goal.as_str())
        .with("version", 1_i64)
        .with("criterion", " ");
    assert!(act(&UPDATE, &call, cleared).is_err_and(|failure| failure.message.starts_with("a goal needs --criterion")));
    assert_eq!(stored(&setting, &goal)?.criterion, "a 10k-row import takes under 2 s");
    Ok(())
}

#[test]
fn a_task_hears_when_it_serves_no_goal_or_joins_two_steps() -> Result<(), Box<dyn Error>> {
    let setting = project("loose")?;
    let call = named(&setting, "human", NOW);
    let joined = titled("task", "Parse tables and load the warehouse")
        .with("criterion", "the import test passes")
        .with("area", "ingest");
    let answer = act(&ADD, &call, joined)?;
    let id = answer
        .strip_prefix("added ")
        .and_then(|rest| rest.split_whitespace().next())
        .ok_or("no id in the answer")?;
    assert!(answer.contains(&format!(
        "! serves no goal: hypha update {id} --link part_of:<goal or task> puts it under one\n"
    )));
    assert!(answer.contains(&format!(
        "! may hold more than one task (\"and\"): if so, split it into parts with hypha add task \"<part>\" --parent \
         {id} --criterion \"<how to tell>\"\n"
    )));
    Ok(())
}

#[test]
fn a_part_takes_the_area_of_its_parent_unless_given_one() -> Result<(), Box<dyn Error>> {
    let setting = project("placed")?;
    let goal = Node {
        area: "ingest/pdf".to_owned(),
        criterion: "every fixture parses".to_owned(),
        ..Node::new("g-0001", Kind::Goal, "Tables parse")
    };
    seed(&setting, goal, "human")?;
    let call = named(&setting, "a", NOW);
    let under = Arguments::default()
        .with("parent", "g-0001")
        .with("criterion", "the span test passes");
    let answer = act(
        &ADD,
        &call,
        titled("task", "Parse spans")
            .with("parent", "g-0001")
            .with("criterion", "spans parse"),
    )?;
    assert!(!answer.contains("no area"), "{answer}");
    assert!(!answer.contains("serves no goal"), "{answer}");
    let part = added(&call, "task", "Parse merged spans", under.clone())?;
    assert_eq!(stored(&setting, &part)?.area, "ingest/pdf");
    let elsewhere = added(&call, "task", "Write the span docs", under.with("area", "docs"))?;
    assert_eq!(stored(&setting, &elsewhere)?.area, "docs");
    Ok(())
}

#[test]
fn a_checkpoint_note_and_a_hint_stay_short() -> Result<(), Box<dyn Error>> {
    let setting = project("notes")?;
    let task = Node {
        criterion: "the span test passes".to_owned(),
        ..Node::new("t-0001", Kind::Task, "Parse spans")
    };
    seed(&setting, task, "human")?;
    claim(&setting, "t-0001", "a", 0, NOW + 3_600)?;
    let call = named(&setting, "a", NOW);
    let long = Arguments::default().with("done", "z".repeat(501));
    assert_eq!(
        told(act(&CHECKPOINT, &call, long).err()),
        Some((
            Code::Argument,
            "--done has 501 characters, more than 500: say it in a few lines, and leave the rest to a finding or a \
             file"
                .to_owned()
        ))
    );
    let human = named(&setting, "human", NOW);
    let hint = Arguments::default().with("text", format!("Look at the parser\n{}", "w".repeat(1_300)));
    assert!(act(&HINT, &human, hint).is_err_and(|failure| failure.message.starts_with("the body has 1300")));
    Ok(())
}
