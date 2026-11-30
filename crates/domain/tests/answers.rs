use hypha_domain::answers::{Briefing, Code, Failure, UNNAMED};

fn briefing() -> Briefing {
    Briefing {
        project: "/work/project".to_owned(),
        agent: Some("a".to_owned()),
        store: "/work/project/.hypha/store.db".to_owned(),
        sqlite: "3.54.1".to_owned(),
        concerns: Vec::new(),
    }
}

#[test]
fn a_briefing_says_where_who_and_that_nothing_needs_attention() {
    let expected = "PROJECT    /work/project\n\
                    YOU        agent a\n\
                    STORE      /work/project/.hypha/store.db (SQLite 3.54.1)\n\
                    ATTENTION  none\n";
    assert_eq!(briefing().to_string(), expected);
}

#[test]
fn an_agent_without_a_name_is_told_how_to_get_one() {
    let text = Briefing {
        agent: None,
        ..briefing()
    }
    .to_string();
    assert!(text.contains(&format!("YOU        {UNNAMED}\n")));
}

#[test]
fn concerns_are_counted_and_listed() {
    let text = Briefing {
        concerns: vec!["first".to_owned(), "second".to_owned()],
        ..briefing()
    }
    .to_string();
    assert!(text.ends_with("ATTENTION  2\n  ! first\n  ! second\n"));
}

#[test]
fn a_failure_reads_as_its_message_and_its_code() {
    let failure = Failure {
        code: Code::Missing,
        message: "no project here".to_owned(),
    };
    assert_eq!(failure.to_string(), "no project here [missing]");
}

#[test]
fn every_code_has_a_name_of_its_own() {
    let names = [Code::Exists, Code::Missing, Code::Storage, Code::Protocol].map(Code::name);
    assert_eq!(names, ["exists", "missing", "storage", "protocol"]);
}
