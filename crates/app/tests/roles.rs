use std::error::Error;
use std::path::PathBuf;

use hypha_app::{
    ADD, Arguments, CLI_LEASE_SECONDS, Call, Edit, INIT, ORIENT, SHOW, STATUS, Setting, admitted, ignored, keep,
    outside, perform, reset, roles,
};
use hypha_domain::answers::Code;
use hypha_store::{drop_role, find, keep_role, read};
use hypha_testkit::fresh;

const NOW: i64 = 100_000;

fn project(name: &str) -> Result<Setting, Box<dyn Error>> {
    let setting = Setting {
        directory: fresh!(name)?,
        agent: None,
        role: None,
        lease: CLI_LEASE_SECONDS,
        run_end: None,
        home: PathBuf::new(),
    };
    perform(&INIT, &Call::new(setting.clone(), NOW, 1, Arguments::default()))?;
    Ok(setting)
}

fn within(setting: &Setting, role: &str) -> Setting {
    Setting {
        agent: Some("a".to_owned()),
        role: Some(role.to_owned()),
        ..setting.clone()
    }
}

fn call(setting: &Setting, arguments: Arguments) -> Call {
    Call::new(setting.clone(), NOW, 3, arguments)
}

fn edit(actions: &str) -> Edit {
    Edit {
        name: "work".to_owned(),
        model: " small ".to_owned(),
        arguments: " --effort low ".to_owned(),
        actions: actions.to_owned(),
        minutes: String::new(),
        prompt: "  Do the task.  ".to_owned(),
    }
}

fn names(setting: &Setting) -> Result<Vec<(String, bool)>, Box<dyn Error>> {
    Ok(roles(&setting.directory)?
        .into_iter()
        .map(|role| (role.profile.name.to_owned(), role.edited))
        .collect())
}

fn added(answer: &str) -> Result<String, Box<dyn Error>> {
    let rest = answer.strip_prefix("added ").ok_or("nothing was added")?;
    Ok(rest.split_whitespace().next().ok_or("no id")?.to_owned())
}

#[test]
fn a_planner_names_what_each_task_it_adds_follows_from() -> Result<(), Box<dyn Error>> {
    let setting = project("roles-sourced")?;
    let goal = Arguments::default()
        .with("kind", "goal")
        .with("title", "Tables reach the warehouse")
        .with("criterion", "a test load arrives");
    let goal = added(&perform(&ADD, &call(&setting, goal))?)?;
    let planner = within(&setting, "plan");
    let task = |title: &str| {
        Arguments::default()
            .with("kind", "task")
            .with("title", title)
            .with("criterion", "it is there")
    };
    let bare = perform(
        &ADD,
        &call(&planner, task("Parse tables").with("parent", goal.as_str())),
    );
    let refused = bare.err().ok_or("a task from nowhere was added")?;
    assert_eq!(refused.code, Code::Argument);
    assert!(
        refused.message.starts_with("say where this task comes from: --from"),
        "{}",
        refused.message
    );
    let loose = perform(&ADD, &call(&planner, task("Load rows")));
    assert_eq!(loose.err().map(|failure| failure.code), Some(Code::Refused));
    let first = task("Parse tables")
        .with("parent", goal.as_str())
        .with("from", vec![goal.clone()]);
    let parsed = added(&perform(&ADD, &call(&planner, first))?)?;
    let part = task("Parse rotated tables").with("parent", parsed.as_str());
    assert!(
        perform(&ADD, &call(&planner, part)).is_ok(),
        "a part follows from its task"
    );
    let by_hand = task("Load rows").with("parent", goal.as_str());
    assert!(
        perform(&ADD, &call(&setting, by_hand)).is_ok(),
        "the human places tasks as they like"
    );
    Ok(())
}

#[test]
fn the_roles_of_a_project_are_the_four_built_in_profiles_until_a_file_changes_one() -> Result<(), Box<dyn Error>> {
    let setting = project("roles-usual")?;
    let usual = [("plan", false), ("work", false), ("review", false), ("tidy", false)];
    assert_eq!(names(&setting)?, usual.map(|(name, edited)| (name.to_owned(), edited)));
    let work = roles(&setting.directory)?.into_iter().nth(1).ok_or("no work role")?;
    assert_eq!(work.actions, ["show", "find", "add", "conclude"]);
    assert!(
        work.prompt
            .starts_with("HOW TO WORK\n- Do this one task and nothing beyond it"),
        "{}",
        work.prompt
    );
    Ok(())
}

#[test]
fn a_kept_role_is_trimmed_stored_and_shown_as_edited_until_it_is_reset() -> Result<(), Box<dyn Error>> {
    let setting = project("roles-keep")?;
    let kept = keep(&setting.directory, &edit("show, conclude ,"))?;
    assert_eq!(
        (
            kept.model.as_str(),
            kept.arguments.as_str(),
            kept.prompt.as_str(),
            kept.edited
        ),
        ("small", "--effort low", "Do the task.\n", true)
    );
    assert_eq!(kept.actions, ["show", "conclude"]);
    let listed = roles(&setting.directory)?;
    assert_eq!(listed.get(1), Some(&kept));
    assert_eq!(
        names(&setting)?,
        [("plan", false), ("work", true), ("review", false), ("tidy", false)]
            .map(|(name, edited)| (name.to_owned(), edited))
    );
    let back = reset(&setting.directory, "work")?;
    assert!(!back.edited && back.model.is_empty());
    assert_eq!(names(&setting)?.iter().filter(|(_, edited)| *edited).count(), 0);
    reset(&setting.directory, "work")?;
    Ok(())
}

#[test]
fn a_role_is_refused_that_names_a_verb_no_agent_has_or_a_role_nobody_has() -> Result<(), Box<dyn Error>> {
    let setting = project("roles-refused")?;
    for (actions, bad) in [("show, stop", "stop"), ("bogus", "bogus")] {
        let failure = keep(&setting.directory, &edit(actions))
            .err()
            .ok_or("kept a bad action")?;
        assert_eq!(failure.code, Code::Argument);
        let start = format!("{bad} is no action of an agent: use some of orient, ");
        assert!(failure.message.starts_with(&start), "{}", failure.message);
    }
    let nobody = Edit {
        name: "ghost".to_owned(),
        ..edit("show")
    };
    let failure = keep(&setting.directory, &nobody)
        .err()
        .ok_or("kept a role nobody has")?;
    assert_eq!(failure.message, "no role ghost: use one of plan, work, review, tidy");
    let failure = reset(&setting.directory, "ghost")
        .err()
        .ok_or("reset a role nobody has")?;
    assert_eq!(failure.code, Code::Argument);
    assert_eq!(names(&setting)?.iter().filter(|(_, edited)| *edited).count(), 0);
    Ok(())
}

#[test]
fn a_run_with_a_role_may_call_only_what_the_role_names() -> Result<(), Box<dyn Error>> {
    let setting = project("roles-admitted")?;
    let added = Arguments::default()
        .with("kind", "task")
        .with("title", "Parse tables")
        .with("criterion", "they parse");
    let made = perform(&ADD, &call(&setting, added))?;
    let id = made.split_whitespace().nth(1).ok_or("no id")?.to_owned();
    let shown = Arguments::default().with("id", id.as_str());
    let work = within(&setting, "work");
    assert!(perform(&SHOW, &call(&work, shown.clone()))?.contains("Parse tables"));
    for verb in [&ORIENT, &STATUS] {
        let failure = perform(verb, &call(&work, Arguments::default()))
            .err()
            .ok_or("a barred verb ran")?;
        assert_eq!(failure.code, Code::Refused);
        assert_eq!(
            failure.message,
            format!(
                "the work role cannot call hypha {}: this run may call show, find, add, conclude",
                verb.name
            )
        );
    }
    keep(&setting.directory, &edit("show, orient"))?;
    perform(&ORIENT, &call(&work, Arguments::default()))?;
    let failure = perform(&ADD, &call(&work, shown)).err().ok_or("a barred verb ran")?;
    assert_eq!(failure.code, Code::Refused);
    Ok(())
}

#[test]
fn a_refused_call_still_counts_as_its_agent_reaching_hypha() -> Result<(), Box<dyn Error>> {
    let setting = project("roles-contact")?;
    let site = find(&setting.directory)?;
    assert_eq!(read(&site, |ledger| ledger.agent("a"))?, None);
    let review = within(&setting, "review");
    let failure = perform(&STATUS, &call(&review, Arguments::default()))
        .err()
        .ok_or("a barred verb ran")?;
    assert_eq!(failure.code, Code::Refused);
    let met = read(&site, |ledger| ledger.agent("a"))?.ok_or("the refused call left no trace")?;
    assert_eq!(met.last_at, NOW);
    let unnamed = Setting { agent: None, ..review };
    perform(&STATUS, &call(&unnamed, Arguments::default()))
        .err()
        .ok_or("a barred verb ran")?;
    assert_eq!(read(&site, |ledger| ledger.agent("human"))?, None);
    Ok(())
}

#[test]
fn a_call_refused_for_its_arguments_still_counts_as_its_agent_reaching_hypha() -> Result<(), Box<dyn Error>> {
    let setting = project("roles-contact-arguments")?;
    let site = find(&setting.directory)?;
    let review = within(&setting, "review");
    let wrong = Arguments::default().with("colour", "red");
    let unnamed = Setting {
        agent: None,
        ..review.clone()
    };
    let failure = perform(&SHOW, &call(&unnamed, wrong.clone()))
        .err()
        .ok_or("an unknown parameter was taken")?;
    assert_eq!(failure.code, Code::Argument);
    assert_eq!(read(&site, |ledger| ledger.agent("human"))?, None);
    let failure = perform(&SHOW, &call(&review, wrong))
        .err()
        .ok_or("an unknown parameter was taken")?;
    assert_eq!(failure.code, Code::Argument);
    let met = read(&site, |ledger| ledger.agent("a"))?.ok_or("the refused call left no trace")?;
    assert_eq!(met.last_at, NOW);
    Ok(())
}

#[test]
fn admission_asks_the_store_only_for_a_run_with_a_role() -> Result<(), Box<dyn Error>> {
    let setting = project("roles-store")?;
    let nowhere = Setting {
        directory: fresh!("roles-nowhere")?,
        ..setting.clone()
    };
    admitted(&SHOW, &call(&nowhere, Arguments::default()))?;
    admitted(&SHOW, &call(&within(&setting, "review"), Arguments::default()))?;
    let failure = admitted(&SHOW, &call(&within(&nowhere, "review"), Arguments::default()))
        .err()
        .ok_or("admitted without a project")?;
    assert_eq!(failure.code, Code::Missing);
    let failure = admitted(&SHOW, &call(&within(&setting, "ghost"), Arguments::default()))
        .err()
        .ok_or("admitted a role nobody has")?;
    assert_eq!(failure.code, Code::Argument);
    Ok(())
}

#[test]
fn a_run_with_a_role_may_not_serve_or_work_and_a_person_may() -> Result<(), Box<dyn Error>> {
    let setting = project("roles-outside")?;
    outside(&setting, "serve")?;
    let failure = outside(&within(&setting, "work"), "serve")
        .err()
        .ok_or("served inside a run")?;
    assert_eq!(failure.code, Code::Refused);
    assert_eq!(
        failure.message,
        "this is a run of the work role, which cannot call hypha serve: do what your brief says, and end as it says"
    );
    Ok(())
}

#[test]
fn a_role_file_of_a_role_that_was_taken_out_is_ignored_and_named_with_the_fix_until_it_is_deleted()
-> Result<(), Box<dyn Error>> {
    let setting = project("roles-retired")?;
    assert_eq!(ignored(&setting.directory)?, Vec::<String>::new());
    let site = find(&setting.directory)?;
    for name in ["decide", "rethink"] {
        keep_role(&site, name, "model: big\n---\nDecide.\n")?;
    }
    let before = names(&setting)?;
    assert_eq!(before.len(), 4);
    assert!(before.iter().all(|(_, edited)| !edited), "{before:?}");
    assert_eq!(
        ignored(&setting.directory)?,
        [
            "the file .hypha/roles/rethink.md is ignored: Hypha has no rethink role any more, and the plan role does \
             its work: delete the file",
            "the file .hypha/roles/decide.md is ignored: Hypha has no decide role any more, and the plan role does \
             its work: delete the file"
        ]
    );
    drop_role(&site, "rethink")?;
    drop_role(&site, "decide")?;
    assert_eq!(ignored(&setting.directory)?, Vec::<String>::new());
    Ok(())
}
