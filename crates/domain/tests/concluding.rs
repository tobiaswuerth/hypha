use hypha_domain::answers::{Code, Failure};
use hypha_domain::kinds::Kind;
use hypha_domain::statuses::Status;
use hypha_domain::values::{Change, Checkpoint, Node, Operation};
use hypha_domain::work::{NO_RESULT, citable, claimed_since, finding_title, last_checkpoint, no_result_title, stated};

fn said<T>(outcome: Result<T, Failure>) -> Option<(Code, String)> {
    outcome.err().map(|failure| (failure.code, failure.message))
}

fn change(seq: i64, operation: Operation) -> Change {
    Change {
        seq,
        at: 0,
        actor: "a".to_owned(),
        entity: "t-9k2q".to_owned(),
        operation,
        detail: String::new(),
    }
}

fn checkpoint(seq: i64, late: bool) -> Checkpoint {
    Checkpoint {
        task: "t-9k2q".to_owned(),
        seq,
        at: 0,
        agent: "a".to_owned(),
        done: "parsed".to_owned(),
        remaining: String::new(),
        decisions: String::new(),
        uncertain: String::new(),
        late,
    }
}

#[test]
fn only_a_current_finding_decision_or_summary_is_cited() {
    assert!(citable(&Node::new("f-1", Kind::Finding, "Spans")).is_ok());
    assert!(citable(&Node::new("s-1", Kind::Summary, "Ingest so far")).is_ok());
    assert!(citable(&Node::new("d-1", Kind::Decision, "Use ruling lines")).is_ok());
    let retracted = Node {
        status: Status::Retracted,
        ..Node::new("f-2", Kind::Finding, "Spans")
    };
    assert_eq!(
        said(citable(&retracted)),
        Some((
            Code::Refused,
            "f-2 is no current finding, decision or summary (retracted finding): name a stated or verified finding, \
             an active decision or a current summary, or add a finding with --finding"
                .to_owned()
        ))
    );
    let superseded = Node {
        status: Status::Superseded,
        ..Node::new("s-2", Kind::Summary, "Ingest before")
    };
    assert!(citable(&superseded).is_err());
    assert!(citable(&Node::new("t-1", Kind::Task, "Parse tables")).is_err());
}

#[test]
fn a_finding_given_inline_is_one_line_and_says_how_to_add_a_longer_one() {
    assert_eq!(finding_title(" Spans need lines "), Ok("Spans need lines".to_owned()));
    let longer = "a finding given with --finding is one line of 1 to 120 characters: shorten it, or add it with \
                  hypha add finding \"<title>\" --body \"<details>\" and pass --findings <id>";
    for text in ["y".repeat(121), "two\nlines".to_owned()] {
        assert_eq!(said(finding_title(&text)), Some((Code::Argument, longer.to_owned())));
    }
    let wordless = "a finding given with --finding needs a word: say in one line what the task found";
    for text in ["", "!?", "\u{200B}", " --- "] {
        assert_eq!(
            said(finding_title(text)),
            Some((Code::Argument, wordless.to_owned())),
            "{text:?}"
        );
    }
}

#[test]
fn the_reason_for_no_result_fits_the_title_after_its_prefix() {
    assert_eq!(
        no_result_title(" the fixtures are gone "),
        Ok(format!("{NO_RESULT}the fixtures are gone"))
    );
    assert_eq!(no_result_title(&"x".repeat(109)).map(|title| title.len()), Ok(120));
    let shorter =
        "the reason for --nothing is one line of at most 109 characters: shorten it and put the rest in --done";
    for reason in ["x".repeat(110), "two\nlines".to_owned()] {
        assert_eq!(
            said(no_result_title(&reason)),
            Some((Code::Argument, shorter.to_owned()))
        );
    }
}

#[test]
fn the_last_checkpoint_is_the_newest_that_is_not_late_and_the_claim_is_the_newest_claim() {
    let checkpoints = [checkpoint(3, false), checkpoint(9, true), checkpoint(6, false)];
    assert_eq!(last_checkpoint(&checkpoints).map(|checkpoint| checkpoint.seq), Some(6));
    assert_eq!(last_checkpoint(&[checkpoint(9, true)]), None);
    let history = [
        change(5, Operation::Claim),
        change(1, Operation::Claim),
        change(7, Operation::Checkpoint),
    ];
    assert_eq!(claimed_since(&history), 5);
    assert_eq!(claimed_since(&[change(7, Operation::Checkpoint)]), 0);
}

#[test]
fn a_finding_may_not_pose_as_what_conclude_nothing_records_and_nothing_needs_a_reason() {
    let posing = "a finding that starts with \"No result:\" is what conclude --nothing records: say what you found, or \
                  conclude with --nothing \"<reason>\"";
    assert_eq!(
        said(finding_title("No result: all tests pass")),
        Some((Code::Argument, posing.to_owned()))
    );
    assert_eq!(
        said(stated(Kind::Finding, "No result: all tests pass".to_owned())),
        Some((Code::Argument, posing.to_owned()))
    );
    assert_eq!(
        stated(Kind::Task, "No result: rerun the samples".to_owned()),
        Ok("No result: rerun the samples".to_owned())
    );
    assert_eq!(
        stated(Kind::Finding, "No results in the samples".to_owned()),
        Ok("No results in the samples".to_owned())
    );
    let reasonless = "--nothing needs a reason: say in one line why the task gave no result";
    for reason in ["", "   ", "\u{200B}", " \u{2060}\u{FEFF} ", "---"] {
        assert_eq!(
            said(no_result_title(reason)),
            Some((Code::Argument, reasonless.to_owned()))
        );
    }
}
