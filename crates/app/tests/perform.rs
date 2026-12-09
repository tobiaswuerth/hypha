use std::error::Error;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;

use hypha_app::{
    ADD, Arguments, CLI_LEASE_SECONDS, Call, Context, Given, INIT, ORIENT, Opening, Parameter, Setting, Tail, Verb,
    perform,
};
use hypha_domain::answers::{Code, Failure};
use hypha_domain::kinds::{KIND_NAMES, Kind};
use hypha_domain::values::{Change, Node, Operation};
use hypha_store::{Filter, Ledger, Site, busy, find, read, write};
use hypha_testkit::fresh;

const NOW: i64 = 10_000;

const WRITERS: [&str; 12] = [
    "ash", "birch", "cedar", "elm", "fir", "hazel", "larch", "maple", "oak", "pine", "rowan", "yew",
];

const PARAMETERS: [Parameter; 5] = [
    Parameter::text("id", "the node to probe, like t-9k2")
        .positional()
        .required(),
    Parameter::number("count", "how many to list"),
    Parameter::flag("claim", "take the task"),
    Parameter::list("refs", "pointers to evidence, like src/a.rs#L10-20"),
    Parameter::choice("kind", "the kind of node", &KIND_NAMES),
];

const PROBE: Verb = Verb {
    name: "probe",
    summary: "Echo the arguments",
    agents: true,
    tail: Tail::Appended,
    opening: Opening::Find,
    parameters: &PARAMETERS,
    run: echo,
    salvage: None,
};

const FAILING: Verb = Verb {
    name: "failing",
    parameters: &[],
    run: fail,
    ..PROBE
};

const NESTED: Verb = Verb {
    name: "nested",
    parameters: &[],
    run: nest,
    ..PROBE
};

const VIEW: Verb = Verb {
    name: "view",
    agents: false,
    tail: Tail::Inline,
    parameters: &[],
    run: view,
    ..PROBE
};

fn echo(ledger: &mut Ledger<'_>, context: &Context<'_>) -> Result<String, Failure> {
    ledger.newest()?;
    let given = &context.call.arguments;
    Ok(format!(
        "{:?} {:?} {} {:?} {:?}\n",
        given.text("id"),
        given.number("count"),
        given.flag("claim"),
        given.list("refs"),
        given.text("kind")
    ))
}

fn fail(ledger: &mut Ledger<'_>, context: &Context<'_>) -> Result<String, Failure> {
    ledger.insert_node(&Node::new("t-gone", Kind::Task, "Never kept"))?;
    let change = Change {
        seq: 0,
        at: context.call.now,
        actor: context.call.actor.clone(),
        entity: "t-gone".to_owned(),
        operation: Operation::Add,
        detail: String::new(),
    };
    ledger.append(&change)?;
    Err(Failure::new(Code::Refused, "the probe refuses: run it never"))
}

fn nest(ledger: &mut Ledger<'_>, context: &Context<'_>) -> Result<String, Failure> {
    ledger.newest()?;
    write(context.site, |_| Ok(String::new()))
}

fn view(ledger: &mut Ledger<'_>, context: &Context<'_>) -> Result<String, Failure> {
    ledger.newest()?;
    Ok(format!("{:?}\n", context.delta))
}

fn project(name: &str, agent: Option<&str>) -> Result<Setting, Box<dyn Error>> {
    let setting = Setting {
        directory: fresh!(name)?,
        agent: agent.map(str::to_owned),
        role: None,
        lease: CLI_LEASE_SECONDS,
        run_end: None,
        home: PathBuf::new(),
    };
    perform(&INIT, &call(&setting, Arguments::default()))?;
    Ok(setting)
}

fn call(setting: &Setting, arguments: Arguments) -> Call {
    Call::new(setting.clone(), NOW, 7, arguments)
}

fn refused(arguments: Arguments) -> Result<String, Box<dyn Error>> {
    let setting = Setting {
        directory: fresh!("unchecked")?,
        agent: None,
        role: None,
        lease: CLI_LEASE_SECONDS,
        run_end: None,
        home: PathBuf::new(),
    };
    let failure = perform(&PROBE, &call(&setting, arguments))
        .err()
        .ok_or("the probe ran")?;
    assert_eq!(failure.code, Code::Argument);
    Ok(failure.message)
}

fn added(setting: &Setting, writer: &str, entropy: u64) -> Result<String, Failure> {
    let named = Setting {
        agent: Some(writer.to_owned()),
        ..setting.clone()
    };
    let given = Arguments::default()
        .with("kind", "finding")
        .with("title", format!("Write topic {writer}"))
        .with("distinct", true);
    perform(&ADD, &Call::new(named, NOW, entropy, given))
}

fn unregistered(site: &Site) -> Result<Vec<String>, Failure> {
    read(site, |ledger| {
        let agents: Vec<String> = ledger.agents()?.into_iter().map(|agent| agent.name).collect();
        let nodes = ledger.nodes(&Filter::default())?;
        Ok(nodes
            .into_iter()
            .map(|node| node.author)
            .filter(|author| !agents.contains(author))
            .collect())
    })
}

fn authors(site: &Site) -> Result<Vec<String>, Failure> {
    read(site, |ledger| {
        Ok(ledger
            .nodes(&Filter::default())?
            .into_iter()
            .map(|node| node.author)
            .collect())
    })
}

fn watch(site: &Site, done: &AtomicBool) -> Result<Vec<String>, Failure> {
    let mut seen = Vec::new();
    while !done.load(Ordering::Acquire) {
        match unregistered(site) {
            Ok(found) => seen.extend(found),
            Err(failure) if busy(site, &failure) => {}
            Err(failure) => return Err(failure),
        }
    }
    Ok(seen)
}

fn id() -> Arguments {
    Arguments::default().with("id", "t-9k2q")
}

#[test]
fn arguments_that_do_not_fit_the_parameters_are_refused_naming_them() -> Result<(), Box<dyn Error>> {
    assert_eq!(
        refused(id().with("wander", "x"))?,
        "probe has no parameter wander: use one of id, count, claim, refs, kind"
    );
    assert_eq!(
        refused(Arguments::default())?,
        "probe needs id, a text: the node to probe, like t-9k2"
    );
    assert_eq!(
        refused(id().with("count", -1_i64))?,
        "count takes a whole number, not -1: how many to list"
    );
    assert_eq!(
        refused(id().with("count", "many"))?,
        "count takes a whole number, not \"many\": how many to list"
    );
    assert_eq!(
        refused(id().with("claim", "yes"))?,
        "claim takes true or false, not \"yes\": take the task"
    );
    assert_eq!(
        refused(id().with("refs", 1_i64))?,
        "refs takes a list of texts, not 1: pointers to evidence, like src/a.rs#L10-20"
    );
    assert_eq!(
        refused(Arguments::default().with("id", vec!["a".to_owned(), "b".to_owned()]))?,
        "id takes a text, not a list of 2: the node to probe, like t-9k2"
    );
    assert_eq!(
        refused(id().with("count", true))?,
        "count takes a whole number, not true: how many to list"
    );
    let outside = refused(id().with("kind", "gizmo"))?;
    assert!(outside.starts_with("kind takes one of goal, task, question, hypothesis, finding"));
    assert!(outside.ends_with("not \"gizmo\": the kind of node"));
    Ok(())
}

#[test]
fn a_verb_without_parameters_says_to_leave_them_out() -> Result<(), Box<dyn Error>> {
    let setting = project("bare", Some("a"))?;
    let failure = perform(&ORIENT, &call(&setting, Arguments::default().with("x", "y")))
        .err()
        .ok_or("oriented")?;
    assert_eq!(
        failure.message,
        "orient has no parameter x: orient takes none, so leave it out"
    );
    Ok(())
}

#[test]
fn texts_are_read_as_the_form_the_parameter_takes() -> Result<(), Box<dyn Error>> {
    let setting = project("forms", None)?;
    let given = id()
        .with("count", " 12 ")
        .with("claim", "true")
        .with("refs", "a.rs")
        .with("kind", "task");
    let answer = perform(&PROBE, &call(&setting, given))?;
    assert_eq!(answer, "Some(\"t-9k2q\") Some(12) true [\"a.rs\"] Some(\"task\")\n");
    let typed = id()
        .with("count", 3_i64)
        .with("claim", Given::Flag(false))
        .with("refs", vec!["a.rs".to_owned(), "b.rs".to_owned()]);
    let answer = perform(&PROBE, &call(&setting, typed))?;
    assert_eq!(answer, "Some(\"t-9k2q\") Some(3) false [\"a.rs\", \"b.rs\"] None\n");
    let unflagged = perform(&PROBE, &call(&setting, id().with("claim", "false")))?;
    assert_eq!(unflagged, "Some(\"t-9k2q\") None false [] None\n");
    Ok(())
}

#[test]
fn a_named_caller_hears_the_news_after_the_answer() -> Result<(), Box<dyn Error>> {
    let setting = project("appended", Some("a"))?;
    let answer = perform(&PROBE, &call(&setting, id()))?;
    assert_eq!(
        answer,
        "Some(\"t-9k2q\") None false [] None\nSINCE YOUR LAST CALL  first call of a: what others change from now on \
         shows here\n"
    );
    let again = perform(&PROBE, &call(&setting, id()))?;
    assert!(again.ends_with("\nSINCE YOUR LAST CALL  nothing new\n"));
    Ok(())
}

#[test]
fn an_unnamed_command_line_call_hears_no_news_and_moves_no_cursor() -> Result<(), Box<dyn Error>> {
    let setting = project("unnamed", None)?;
    assert!(!perform(&PROBE, &call(&setting, id()))?.contains("SINCE"));
    let failure = perform(&FAILING, &call(&setting, Arguments::default()))
        .err()
        .ok_or("the probe passed")?;
    assert_eq!(failure.message, "the probe refuses: run it never");
    let site = find(&setting.directory)?;
    assert_eq!(read(&site, |ledger| ledger.agents())?, Vec::new());
    Ok(())
}

#[test]
fn a_view_for_the_human_hears_the_news_even_unnamed() -> Result<(), Box<dyn Error>> {
    let setting = project("view", None)?;
    let answer = perform(&VIEW, &call(&setting, Arguments::default()))?;
    assert_eq!(
        answer,
        "Some([\"first call of human: what others change from now on shows here\"])\n"
    );
    Ok(())
}

#[test]
fn a_failed_verb_writes_nothing_and_still_hears_the_news() -> Result<(), Box<dyn Error>> {
    let setting = project("failed", Some("a"))?;
    let failure = perform(&FAILING, &call(&setting, Arguments::default()))
        .err()
        .ok_or("the probe passed")?;
    assert_eq!(failure.code, Code::Refused);
    assert_eq!(
        failure.to_string(),
        "the probe refuses: run it never [refused]\nSINCE YOUR LAST CALL  first call of a: what others change from \
         now on shows here"
    );
    let site = find(&setting.directory)?;
    assert_eq!(read(&site, |ledger| ledger.node("t-gone"))?, None);
    assert_eq!(read(&site, |ledger| ledger.newest())?, 0);
    Ok(())
}

#[test]
fn a_call_that_finds_the_store_busy_writes_nothing_and_says_so() -> Result<(), Box<dyn Error>> {
    let setting = project("busy", Some("a"))?;
    let failure = perform(&NESTED, &call(&setting, Arguments::default()))
        .err()
        .ok_or("the nested write passed")?;
    let site = find(&setting.directory)?;
    assert_eq!(failure.code, Code::Storage);
    assert_eq!(
        failure.message,
        format!(
            "{} stayed busy with other calls for 5 s, so this call wrote nothing: try again",
            site.store.display()
        )
    );
    assert_eq!(read(&site, |ledger| ledger.agents())?, Vec::new());
    assert_eq!(read(&site, |ledger| ledger.newest())?, 0);
    Ok(())
}

#[test]
fn a_verb_and_its_tail_commit_together() -> Result<(), Box<dyn Error>> {
    let setting = project("together", None)?;
    let site = find(&setting.directory)?;
    let done = AtomicBool::new(false);
    let (answers, watched) = thread::scope(|scope| {
        let watcher = scope.spawn(|| watch(&site, &done));
        let answers: Vec<Result<String, Failure>> = (1..)
            .zip(WRITERS)
            .map(|(entropy, writer)| added(&setting, writer, entropy))
            .collect();
        done.store(true, Ordering::Release);
        (answers, watcher.join())
    });
    let written = authors(&site)?;
    for (writer, answer) in WRITERS.into_iter().zip(answers) {
        let nodes = written.iter().filter(|author| *author == writer).count();
        match answer {
            Ok(text) => {
                assert!(text.contains("\nSINCE YOUR LAST CALL  first call of "));
                assert_eq!(nodes, 1, "{writer} was answered but its node is missing");
            }
            Err(failure) => {
                assert!(busy(&site, &failure), "{failure:?}");
                assert_eq!(nodes, 0, "{writer} was refused as busy but wrote");
            }
        }
    }
    let torn = watched.ok().ok_or("the watcher stopped")??;
    assert_eq!(torn, Vec::<String>::new());
    assert_eq!(unregistered(&site)?, Vec::<String>::new());
    Ok(())
}

#[test]
fn a_verb_that_finds_its_project_fails_where_there_is_none() -> Result<(), Box<dyn Error>> {
    let setting = Setting {
        directory: fresh!("nowhere")?,
        agent: Some("a".to_owned()),
        role: None,
        lease: CLI_LEASE_SECONDS,
        run_end: None,
        home: PathBuf::new(),
    };
    let failure = perform(&PROBE, &call(&setting, id())).err().ok_or("found a project")?;
    assert_eq!(failure.code, Code::Missing);
    assert!(failure.message.ends_with("run hypha init in the project's folder"));
    Ok(())
}
