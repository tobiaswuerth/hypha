use hypha_domain::answers::Code;
use hypha_domain::kinds::{KIND_NAMES, KINDS, Kind, kind_of};
use hypha_domain::statuses::Status;

#[test]
fn every_kind_has_its_name_and_prefix() {
    let named: Vec<(&str, &str)> = KINDS.iter().map(|kind| (kind.name(), kind.prefix())).collect();
    let expected = [
        ("goal", "g"),
        ("task", "t"),
        ("question", "q"),
        ("hypothesis", "hy"),
        ("finding", "f"),
        ("decision", "d"),
        ("hint", "h"),
        ("summary", "s"),
    ];
    assert_eq!(named, expected);
    assert_eq!(KINDS.map(Kind::name), KIND_NAMES);
}

#[test]
fn every_kind_has_its_statuses_and_starts_at_the_first() {
    let expected: [(Kind, &[Status]); 8] = [
        (Kind::Goal, &[Status::Open, Status::Met, Status::Dropped, Status::Later]),
        (
            Kind::Task,
            &[
                Status::Open,
                Status::Claimed,
                Status::Done,
                Status::Dropped,
                Status::Later,
            ],
        ),
        (Kind::Question, &[Status::Open, Status::Answered, Status::Dropped]),
        (
            Kind::Hypothesis,
            &[Status::Open, Status::Supported, Status::Refuted, Status::Dropped],
        ),
        (
            Kind::Finding,
            &[Status::Stated, Status::Verified, Status::Superseded, Status::Retracted],
        ),
        (Kind::Decision, &[Status::Active, Status::Superseded]),
        (Kind::Hint, &[Status::Active, Status::Acknowledged, Status::Expired]),
        (Kind::Summary, &[Status::Current, Status::Superseded]),
    ];
    for (kind, statuses) in expected {
        assert_eq!(kind.statuses(), statuses, "{kind}");
        assert_eq!(Some(&kind.initial()), statuses.first(), "{kind}");
    }
}

#[test]
fn only_goals_tasks_questions_and_hypotheses_block() {
    let blockers: Vec<Kind> = KINDS.into_iter().filter(|kind| kind.blocker()).collect();
    assert_eq!(blockers, [Kind::Goal, Kind::Task, Kind::Question, Kind::Hypothesis]);
}

#[test]
fn a_kind_is_read_from_its_name_and_from_an_id() {
    for kind in KINDS {
        assert_eq!(Kind::named(kind.name()), Some(kind));
        assert_eq!(Kind::of_id(&format!("{}-7k2q", kind.prefix())), Some(kind));
        assert_eq!(kind.to_string(), kind.name());
    }
    assert_eq!(Kind::named("idea"), None);
    assert_eq!(Kind::of_id("x-7k2q"), None);
    assert_eq!(Kind::of_id("t7k2q"), None);
}

#[test]
fn every_kind_has_a_plural() {
    let plurals = KINDS.map(Kind::plural);
    assert_eq!(
        plurals,
        [
            "goals",
            "tasks",
            "questions",
            "hypotheses",
            "findings",
            "decisions",
            "hints",
            "summaries"
        ]
    );
}

#[test]
fn a_kind_is_read_from_its_name_or_refused_with_the_names() {
    for kind in KINDS {
        assert_eq!(kind_of(kind.name()), Ok(kind));
    }
    let failure = kind_of("gizmo").err().map(|failure| (failure.code, failure.message));
    let message = "gizmo is no kind: use one of goal, task, question, hypothesis, finding, decision, hint, summary";
    assert_eq!(failure, Some((Code::Argument, message.to_owned())));
}
