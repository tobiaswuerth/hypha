use hypha_app::{Arguments, Form, Given, MCP, ORIENT, Parameter, RUN, SERVE, VERBS, Verb, WEB, WORK};
use hypha_cli::{
    Exit, HOSTING, Hosting, Invocation, Message, NAME, RUNNING, SERVING, VIEWING, WORKING, answer, parse, parse_with,
};
use hypha_domain::answers::{Code, Failure};
use hypha_domain::kinds::KIND_NAMES;

const PARAMETERS: [Parameter; 6] = [
    Parameter::choice("kind", "the kind of node", &KIND_NAMES)
        .positional()
        .required(),
    Parameter::text("title", "one line").positional(),
    Parameter::number("count", "how many to list"),
    Parameter::flag("claim", "take the task"),
    Parameter::list("refs", "pointers to evidence, like src/a.rs#L10-20"),
    Parameter::text("area", "a path like ingest/pdf"),
];

const PROBE: Verb = Verb {
    name: "probe",
    summary: "Echo the arguments",
    parameters: &PARAMETERS,
    ..ORIENT
};

const PROBES: [Verb; 1] = [PROBE];

fn line(arguments: &[&str]) -> Vec<String> {
    [NAME]
        .iter()
        .chain(arguments)
        .map(|&argument| argument.to_owned())
        .collect()
}

fn invoked(arguments: &[&str]) -> Invocation {
    parse(&line(arguments))
}

fn probed(arguments: &[&str]) -> Option<Arguments> {
    match parse_with(&PROBES, &line(arguments)) {
        Invocation::Run(verb, given) if verb.name == PROBE.name => Some(given),
        Invocation::Run(..)
        | Invocation::Mcp
        | Invocation::Web(_)
        | Invocation::Host(_)
        | Invocation::Supervise(..)
        | Invocation::Work(..)
        | Invocation::Say(_) => None,
    }
}

fn said_by(verbs: &'static [Verb], arguments: &[&str]) -> Message {
    match parse_with(verbs, &line(arguments)) {
        Invocation::Say(message) => message,
        Invocation::Run(..)
        | Invocation::Mcp
        | Invocation::Web(_)
        | Invocation::Host(_)
        | Invocation::Supervise(..)
        | Invocation::Work(..) => Message {
            text: String::new(),
            exit: Exit::Answered,
        },
    }
}

#[test]
fn every_verb_of_the_table_is_a_command() {
    for verb in &VERBS {
        let needed = verb
            .parameters
            .iter()
            .filter(|parameter| parameter.positional && parameter.required)
            .map(|parameter| match parameter.form {
                Form::Choice(choices) => choices.first().copied().unwrap_or_default(),
                Form::Text | Form::Number | Form::Flag | Form::List => "x",
            });
        let words: Vec<&str> = [verb.name].into_iter().chain(needed).collect();
        assert!(matches!(invoked(&words), Invocation::Run(found, _) if found.name == verb.name));
    }
}

#[test]
fn mcp_serves() {
    assert!(matches!(invoked(&[MCP]), Invocation::Mcp));
    assert!(matches!(parse_with(&PROBES, &line(&[MCP])), Invocation::Mcp));
}

#[test]
fn web_serves_the_view_on_a_free_port_or_the_one_given() {
    assert!(matches!(invoked(&[WEB]), Invocation::Web(0)));
    assert!(matches!(invoked(&[WEB, "--port", "8080"]), Invocation::Web(8080)));
    assert!(matches!(parse_with(&PROBES, &line(&[WEB])), Invocation::Web(0)));
    for port in ["65536", "-1", "eighty"] {
        let refused = said_by(&VERBS, &[WEB, "--port", port]);
        assert_eq!(refused.exit, Exit::Failed, "{port}");
        assert!(refused.text.contains(port), "{}", refused.text);
    }
    let help = said_by(&VERBS, &[WEB, "--help"]);
    assert!(help.text.contains("--port <port>") && help.text.contains("0 picks a free one"));
}

#[test]
fn run_supervises_a_named_command_with_its_own_arguments() {
    let words = |line: &[&str]| line.iter().map(|&word| word.to_owned()).collect::<Vec<String>>();
    for given in [
        [RUN, "a", "--", "agent", "--model", "small"].as_slice(),
        [RUN, "a", "agent", "--model", "small"].as_slice(),
    ] {
        let expected = words(&["agent", "--model", "small"]);
        assert!(
            matches!(invoked(given), Invocation::Supervise(name, command) if name == "a" && command == expected),
            "{given:?}"
        );
    }
    let without = said_by(&VERBS, &[RUN, "a"]);
    assert!(
        without.exit == Exit::Failed && without.text.contains("<command>..."),
        "{}",
        without.text
    );
    let help = said_by(&VERBS, &[RUN, "--help"]);
    assert!(help.text.contains(RUNNING), "{}", help.text);
}

#[test]
fn work_takes_a_name_a_command_with_its_own_arguments_and_at_most_one_task() {
    let expected: Vec<String> = ["agent", "--prompt", "{brief}"].map(str::to_owned).to_vec();
    assert!(matches!(
        invoked(&[WORK, "a", "--", "agent", "--prompt", "{brief}"]),
        Invocation::Work(name, None, command) if name == "a" && command == expected
    ));
    assert!(matches!(
        invoked(&[WORK, "a", "--task", "t-9k2q", "--", "agent", "--prompt", "{brief}"]),
        Invocation::Work(name, Some(task), command) if name == "a" && task == "t-9k2q" && command == expected
    ));
    let without = said_by(&VERBS, &[WORK, "a"]);
    assert!(
        without.exit == Exit::Failed && without.text.contains("<command>..."),
        "{}",
        without.text
    );
    let help = said_by(&VERBS, &[WORK, "--help"]);
    assert!(
        help.text.contains(WORKING) && help.text.contains("{brief}") && help.text.contains("--task <task>"),
        "{}",
        help.text
    );
}

#[test]
fn every_form_of_parameter_is_read_into_the_arguments() {
    let given = probed(&[
        "probe", "finding", "Spans", "--count", "-2", "--claim", "--refs", "a.rs,b", "--refs", "c.rs", "--area", "x",
    ]);
    let expected = Arguments::default()
        .with("kind", "finding")
        .with("title", "Spans")
        .with("count", -2_i64)
        .with("claim", Given::Flag(true))
        .with("refs", vec!["a.rs,b".to_owned(), "c.rs".to_owned()])
        .with("area", "x");
    assert_eq!(given, Some(expected));
}

#[test]
fn parameters_left_out_are_not_given() {
    assert_eq!(
        probed(&["probe", "task"]),
        Some(Arguments::default().with("kind", "task"))
    );
}

#[test]
fn a_choice_outside_its_list_is_refused_naming_the_choices() {
    let refused = said_by(&PROBES, &["probe", "gizmo"]);
    assert_eq!(refused.exit, Exit::Failed);
    assert!(refused.text.contains("gizmo"));
    assert!(refused.text.contains("goal, task, question"));
}

#[test]
fn a_missing_positional_or_a_wrong_number_is_refused() {
    assert_eq!(said_by(&PROBES, &["probe"]).exit, Exit::Failed);
    let refused = said_by(&PROBES, &["probe", "task", "--count", "many"]);
    assert_eq!(refused.exit, Exit::Failed);
    assert!(refused.text.contains("many"));
}

#[test]
fn help_of_a_verb_lists_its_parameters_with_their_summaries() {
    let help = said_by(&PROBES, &["probe", "--help"]);
    assert_eq!(help.exit, Exit::Answered);
    for parameter in &PARAMETERS {
        assert!(
            help.text.contains(parameter.summary),
            "{} in {}",
            parameter.summary,
            help.text
        );
    }
    assert!(help.text.contains("--refs <refs>"));
    assert!(help.text.contains("--claim"));
}

#[test]
fn help_of_a_list_says_to_repeat_its_option_for_more() {
    let help = said_by(&PROBES, &["probe", "--help"]);
    let refs = "pointers to evidence, like src/a.rs#L10-20; repeat --refs for more\n";
    assert!(help.text.contains(refs), "{}", help.text);
    assert_eq!(help.text.matches("; repeat").count(), 1, "{}", help.text);
}

#[test]
fn the_version_is_said_without_failing() {
    let expected = Message {
        text: format!("{NAME} {}\n", env!("CARGO_PKG_VERSION")),
        exit: Exit::Answered,
    };
    assert_eq!(said_by(&VERBS, &["--version"]), expected);
}

#[test]
fn help_lists_every_command_with_its_summary() {
    let help = said_by(&VERBS, &["--help"]);
    assert_eq!(help.exit, Exit::Answered);
    assert!(help.text.contains(SERVING) && help.text.contains(VIEWING));
    assert!(VERBS.iter().all(|verb| help.text.contains(verb.summary)));
}

#[test]
fn an_unknown_command_fails_and_names_it() {
    let refused = said_by(&VERBS, &["wander"]);
    assert_eq!(refused.exit, Exit::Failed);
    assert!(refused.text.contains("wander"));
}

#[test]
fn no_command_fails_with_the_help() {
    let refused = said_by(&VERBS, &[]);
    assert_eq!(refused.exit, Exit::Failed);
    assert!(refused.text.contains(SERVING));
}

#[test]
fn an_answer_is_said_as_it_reads() {
    assert_eq!(
        answer(Ok("done\n")),
        Message {
            text: "done\n".to_owned(),
            exit: Exit::Answered
        }
    );
}

#[test]
fn a_failure_is_said_as_an_error() {
    let failure = Failure {
        code: Code::Missing,
        message: "no project".to_owned(),
    };
    let expected = Message {
        text: "error: no project [missing]\n".to_owned(),
        exit: Exit::Failed,
    };
    assert_eq!(answer::<&str>(Err(failure)), expected);
}

#[test]
fn a_refusal_by_one_of_the_rules_ends_apart_from_other_failures() {
    let failure = Failure::new(Code::Refused, "t-0001 is held by b");
    let expected = Message {
        text: "error: t-0001 is held by b [refused]\n".to_owned(),
        exit: Exit::Refused,
    };
    assert_eq!(answer::<&str>(Err(failure)), expected);
}

#[test]
fn an_exit_is_the_status_a_harness_reads() {
    let statuses = [Exit::Answered, Exit::Failed, Exit::Refused].map(Exit::code);
    assert_eq!(statuses, [0, 1, 2]);
}

#[test]
fn serve_takes_its_limits_and_the_command_that_starts_an_agent() {
    let view = Hosting {
        port: 0,
        workers: 1,
        runs: 30,
        every: 5,
        command: Vec::new(),
    };
    assert!(matches!(invoked(&[SERVE]), Invocation::Host(hosting) if hosting == view));
    let given = [
        SERVE,
        "--port",
        "8080",
        "--workers",
        "3",
        "--runs",
        "9",
        "--every",
        "2",
        "--",
        "agent",
        "--prompt",
        "{brief}",
    ];
    let scheduled = Hosting {
        port: 8080,
        workers: 3,
        runs: 9,
        every: 2,
        command: ["agent", "--prompt", "{brief}"].map(str::to_owned).to_vec(),
    };
    assert!(matches!(invoked(&given), Invocation::Host(hosting) if hosting == scheduled));
    for (flag, value) in [("--workers", "0"), ("--runs", "none"), ("--every", "0")] {
        let refused = said_by(&VERBS, &[SERVE, flag, value]);
        assert_eq!(refused.exit, Exit::Failed, "{flag}");
        assert!(refused.text.contains(value), "{}", refused.text);
    }
    let help = said_by(&VERBS, &[SERVE, "--help"]);
    assert!(
        help.text.contains(HOSTING) && help.text.contains("--workers <workers>") && help.text.contains("{file}"),
        "{}",
        help.text
    );
}
