use hypha_app::VERBS;
use hypha_cli::{Invocation, Message, NAME, SERVE, SERVING, answer, parse};
use hypha_domain::answers::{Code, Failure};

fn invoked(arguments: &[&str]) -> Invocation {
    let line: Vec<String> = [NAME]
        .iter()
        .chain(arguments)
        .map(|&argument| argument.to_owned())
        .collect();
    parse(&line)
}

fn said(arguments: &[&str]) -> Option<Message> {
    match invoked(arguments) {
        Invocation::Say(message) => Some(message),
        Invocation::Run(_) | Invocation::Serve => None,
    }
}

#[test]
fn every_verb_of_the_table_is_a_command() {
    for verb in &VERBS {
        assert!(matches!(invoked(&[verb.name]), Invocation::Run(found) if found.name == verb.name));
    }
}

#[test]
fn mcp_serves() {
    assert!(matches!(invoked(&[SERVE]), Invocation::Serve));
}

#[test]
fn the_version_is_said_without_failing() {
    let expected = Message {
        text: format!("{NAME} {}\n", env!("CARGO_PKG_VERSION")),
        failed: false,
    };
    assert_eq!(said(&["--version"]), Some(expected));
}

#[test]
fn help_lists_every_command_with_its_summary() {
    let help = said(&["--help"]).unwrap_or(Message {
        text: String::new(),
        failed: true,
    });
    assert!(!help.failed);
    assert!(help.text.contains(SERVING));
    assert!(VERBS.iter().all(|verb| help.text.contains(verb.summary)));
}

#[test]
fn an_unknown_command_fails_and_names_it() {
    let refused = said(&["wander"]).unwrap_or(Message {
        text: String::new(),
        failed: false,
    });
    assert!(refused.failed);
    assert!(refused.text.contains("wander"));
}

#[test]
fn no_command_fails_with_the_help() {
    let refused = said(&[]).unwrap_or(Message {
        text: String::new(),
        failed: false,
    });
    assert!(refused.failed);
    assert!(refused.text.contains(SERVING));
}

#[test]
fn an_answer_is_said_as_it_reads() {
    assert_eq!(
        answer(Ok("done\n")),
        Message {
            text: "done\n".to_owned(),
            failed: false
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
        failed: true,
    };
    assert_eq!(answer::<&str>(Err(failure)), expected);
}
