mod acts;
mod common;

use std::error::Error;

use acts::{act, added, stored};
use common::{NOW, claim, named, project, seed};
use hypha_app::{ADD, Arguments, CHECKPOINT, CONCLUDE, HINT, NEXT, UPDATE};
use hypha_domain::answers::{Code, Failure};
use hypha_domain::kinds::Kind;
use hypha_domain::statuses::Status;
use hypha_domain::values::Node;
use hypha_store::{Filter, find, read};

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

fn summary(body: &str) -> Arguments {
    Arguments::default()
        .with("kind", "summary")
        .with("title", "Where the import stands")
        .with("body", body)
}

#[test]
fn an_agent_s_summary_of_the_whole_project_names_the_nodes_each_of_its_lines_rests_on() -> Result<(), Box<dyn Error>> {
    let setting = project("overview-cited")?;
    seed(
        &setting,
        Node::new("g-0001", Kind::Goal, "Cut the import time"),
        "human",
    )?;
    seed(&setting, Node::new("f-0001", Kind::Finding, "Inserts are slow"), "a")?;
    let call = named(&setting, "a", NOW);
    let bare = act(&ADD, &call, summary("g-0001 is open (g-0001)\nThe inserts are slow")).err();
    assert_eq!(
        bare.map(|failure| (failure.code, failure.message.lines().next().map(str::to_owned))),
        Some((
            Code::Argument,
            Some(
                "line 2 of the summary of the project names no node: end it with the ids it rests on, like \
                 (g-1a2b, f-31cq), or leave the claim out"
                    .to_owned()
            )
        ))
    );
    let unknown = act(&ADD, &call, summary("g-0001 waits on t-zzzz")).err();
    assert_eq!(
        unknown.map(|failure| failure.message.lines().next().map(str::to_owned)),
        Some(Some(
            "the summary of the project names t-zzzz, which is no node: hypha find finds the id it means".to_owned()
        ))
    );
    let first = added(
        &call,
        "summary",
        "Where the import stands",
        Arguments::default().with("body", "g-0001 open: inserts are slow (f-0001)\n\n(g-0001)"),
    )?;
    let second = added(
        &call,
        "summary",
        "Where the import stands now",
        Arguments::default().with("body", "g-0001 open, f-0001 not verified yet"),
    )?;
    assert_eq!(stored(&setting, &first)?.status, Status::Superseded);
    assert_eq!(stored(&setting, &second)?.status, Status::Current);
    let area = Arguments::default()
        .with("area", "ingest")
        .with("body", "inserts are slow");
    added(&call, "summary", "Where ingest stands", area)?;
    let human = named(&setting, "human", NOW);
    let own = added(
        &human,
        "summary",
        "Where the import stands, as I see it",
        Arguments::default().with("body", "The inserts are slow\nNothing waits on me"),
    )?;
    assert_eq!(stored(&setting, &second)?.status, Status::Superseded);
    assert_eq!(stored(&setting, &own)?.status, Status::Current);
    Ok(())
}

#[test]
fn a_control_character_in_any_text_an_agent_writes_is_refused_and_nothing_is_written() -> Result<(), Box<dyn Error>> {
    let setting = project("plain")?;
    let call = named(&setting, "a", NOW);
    let site = find(&setting.directory)?;
    let before = read(&site, |ledger| ledger.newest())?;
    let tagged = titled("finding", "Tagged").with("tags", vec!["ok".to_owned(), "bad\u{7}".to_owned()]);
    let cases = [
        (
            titled("finding", "Fix it\u{1b}[2J"),
            "--title holds the control character U+001B",
        ),
        (tagged, "--tags holds the control character U+0007"),
        (
            titled("finding", "Bodied").with("body", "fine\n\u{202e}reversed"),
            "--body holds the control character U+202E",
        ),
    ];
    for (arguments, said) in cases {
        let failure = act(&ADD, &call, arguments).err().ok_or("added a control character")?;
        assert_eq!(failure.code, Code::Argument);
        assert!(failure.message.starts_with(said), "{}", failure.message);
    }
    assert_eq!(read(&site, |ledger| ledger.newest())?, before);
    assert_eq!(read(&site, |ledger| ledger.nodes(&Filter::default()))?.len(), 0);
    let lines = titled("finding", "Lines kept").with("body", "one\r\ntwo\tcolumns");
    let kept = act(&ADD, &call, lines)?;
    let id = kept.split_whitespace().nth(1).ok_or("no id")?;
    assert_eq!(stored(&setting, id)?.body, "one\ntwo\tcolumns");
    Ok(())
}

#[test]
fn a_finding_that_poses_as_no_result_is_refused_in_add_and_in_conclude() -> Result<(), Box<dyn Error>> {
    let setting = project("posing")?;
    seed(&setting, Node::new("t-0001", Kind::Task, "Parse tables"), "human")?;
    let call = named(&setting, "a", NOW);
    let posed = act(&ADD, &call, titled("finding", "No result: all tests pass")).err();
    assert_eq!(told(posed).map(|(code, _)| code), Some(Code::Argument));
    act(&NEXT, &call, Arguments::default().with("claim", true))?;
    let inline = Arguments::default().with("finding", vec!["No result: all tests pass".to_owned()]);
    let concluded = act(&CONCLUDE, &call, inline).err();
    assert_eq!(told(concluded).map(|(code, _)| code), Some(Code::Argument));
    let empty = act(&CONCLUDE, &call, Arguments::default().with("nothing", "")).err();
    assert_eq!(
        told(empty),
        Some((
            Code::Argument,
            "--nothing needs a reason: say in one line why the task gave no result".to_owned()
        ))
    );
    assert_eq!(stored(&setting, "t-0001")?.status, Status::Claimed);
    Ok(())
}
