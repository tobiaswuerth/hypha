use hypha_domain::answers::{CODES, Code, Failure};

#[test]
fn a_failure_reads_as_its_message_and_its_code() {
    let failure = Failure {
        code: Code::Missing,
        message: "no project here".to_owned(),
    };
    assert_eq!(failure.to_string(), "no project here [missing]");
}

#[test]
fn the_code_follows_the_first_line_of_a_longer_message() {
    let failure = Failure::new(Code::Refused, "t-9k2 is held by b\nSINCE YOUR LAST CALL  nothing new");
    assert_eq!(
        failure.to_string(),
        "t-9k2 is held by b [refused]\nSINCE YOUR LAST CALL  nothing new"
    );
}

#[test]
fn every_code_has_a_name_of_its_own() {
    let names = CODES.map(Code::name);
    assert_eq!(
        names,
        [
            "exists", "missing", "storage", "protocol", "argument", "refused", "conflict", "similar"
        ]
    );
}

#[test]
fn a_failure_is_made_from_its_code_and_any_text() {
    let failure = Failure::new(Code::Refused, "no");
    assert_eq!(
        failure,
        Failure {
            code: Code::Refused,
            message: "no".to_owned()
        }
    );
    assert_eq!(failure.to_string(), "no [refused]");
}
