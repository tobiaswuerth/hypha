use hypha_domain::answers::{Code, Failure};
use hypha_domain::fields::{
    DEFAULT_PRIORITY, FIELDS, Field, HIGHEST_PRIORITY, LOWEST_PRIORITY, MOST_BODY_CHARS, MOST_CRITERION_CHARS,
    MOST_NOTE_CHARS, MOST_TITLE_CHARS, acknowledging, area, awaited, body, caller, changeable, criterion, hint_text,
    joined, note, priority, recipient, refs, tags, title, within,
};
use hypha_domain::kinds::{KINDS, Kind};
use hypha_domain::statuses::Status;
use hypha_domain::values::Node;

fn strings(items: &[&str]) -> Vec<String> {
    items.iter().map(|&item| item.to_owned()).collect()
}

fn message<T>(outcome: Result<T, Failure>) -> Option<(Code, String)> {
    outcome.err().map(|failure| (failure.code, failure.message))
}

#[test]
fn a_title_is_one_trimmed_line_of_at_most_the_limit() {
    assert_eq!(
        title("  Column spans appear only with ruling lines \n"),
        Ok("Column spans appear only with ruling lines".to_owned())
    );
    let longest = "é".repeat(MOST_TITLE_CHARS);
    assert_eq!(title(&longest), Ok(longest.clone()));
}

#[test]
fn a_title_that_is_empty_long_or_split_is_refused_with_the_fix() {
    assert_eq!(
        message(title(" ")),
        Some((
            Code::Argument,
            "a title needs a word: say in one line what the node holds".to_owned()
        ))
    );
    assert_eq!(
        message(title("first\nsecond")),
        Some((Code::Argument, "a title is one line: put the rest in --body".to_owned()))
    );
    assert_eq!(
        message(title(&"x".repeat(MOST_TITLE_CHARS + 10))),
        Some((
            Code::Argument,
            "the title has 130 characters, more than 120: shorten it and put the rest in --body".to_owned()
        ))
    );
}

#[test]
fn a_body_and_a_note_are_trimmed_and_kept_short() {
    assert_eq!(
        body("  Start with the header. \n"),
        Ok("Start with the header.".to_owned())
    );
    let longest = "é".repeat(MOST_BODY_CHARS);
    assert_eq!(body(&longest), Ok(longest.clone()));
    assert_eq!(
        message(body(&"x".repeat(MOST_BODY_CHARS + 1))),
        Some((
            Code::Argument,
            "the body has 1201 characters, more than 1200: keep its gist here and put the rest in a file you name \
             with --refs"
                .to_owned()
        ))
    );
    assert_eq!(note("done", " parsed the header "), Ok("parsed the header".to_owned()));
    assert_eq!(
        message(note("remaining", &"x".repeat(MOST_NOTE_CHARS + 1))),
        Some((
            Code::Argument,
            "--remaining has 501 characters, more than 500: say it in a few lines, and leave the rest to a finding or \
             a file"
                .to_owned()
        ))
    );
}

#[test]
fn a_goal_and_a_task_need_a_short_criterion() {
    assert_eq!(
        criterion(Kind::Task, " the parser test passes "),
        Ok("the parser test passes".to_owned())
    );
    assert_eq!(criterion(Kind::Hypothesis, " "), Ok(String::new()));
    assert_eq!(
        message(criterion(Kind::Goal, " ")),
        Some((
            Code::Argument,
            "a goal needs --criterion: how anyone can tell it is met, like \"a 10k-row import takes under 2 s\""
                .to_owned()
        ))
    );
    assert_eq!(
        message(criterion(Kind::Task, "")),
        Some((
            Code::Argument,
            "a task needs --criterion: how anyone can tell it is done, like \"the import test passes\"".to_owned()
        ))
    );
    assert_eq!(
        message(criterion(Kind::Hypothesis, &"x".repeat(MOST_CRITERION_CHARS + 1))),
        Some((
            Code::Argument,
            "the criterion has 241 characters, more than 240: name the one check that tells, and put the rest in \
             --body"
                .to_owned()
        ))
    );
}

#[test]
fn a_title_that_joins_steps_is_told_apart() {
    assert_eq!(joined("Parse tables and load the warehouse"), Some("and"));
    assert_eq!(joined("Parse tables AND fonts"), Some("and"));
    assert_eq!(joined("Parse tables & fonts"), Some("&"));
    assert_eq!(joined("Parse tables + fonts"), Some("+"));
    assert_eq!(joined("Parse tables; load them"), Some(";"));
    assert_eq!(joined("Handle the Android build"), None);
    assert_eq!(joined("Parse the tables of a scan"), None);
}

#[test]
fn an_area_is_a_lower_case_path_trimmed_of_spaces_and_slashes() {
    assert_eq!(area(" /Ingest/PDF/ "), Ok("ingest/pdf".to_owned()));
    assert_eq!(area("eval"), Ok("eval".to_owned()));
    assert_eq!(area(" / "), Ok(String::new()));
}

#[test]
fn an_area_with_spaces_or_empty_parts_is_refused() {
    let fix = "write it like topic/subtopic, without spaces or empty parts";
    assert_eq!(
        message(area("ingest//pdf")),
        Some((Code::Argument, format!("area \"ingest//pdf\" is no path: {fix}")))
    );
    assert_eq!(
        message(area("ingest/pdf tables")),
        Some((Code::Argument, format!("area \"ingest/pdf tables\" is no path: {fix}")))
    );
}

#[test]
fn tags_are_lower_case_words_without_repeats() {
    assert_eq!(
        tags(&strings(&["OCR", " layout ", "", "ocr"])),
        Ok(strings(&["ocr", "layout"]))
    );
    assert_eq!(tags(&[]), Ok(Vec::new()));
}

#[test]
fn a_tag_with_a_space_is_refused_with_a_joined_word() {
    assert_eq!(
        message(tags(&strings(&["ok", "OCR path"]))),
        Some((
            Code::Argument,
            "tag \"ocr path\" has a space: write each tag as one word, like ocr-path".to_owned()
        ))
    );
}

#[test]
fn refs_are_trimmed_lines_without_repeats() {
    let given = strings(&[" src/a.rs#L10-20 ", "", "docs:specs/pdf.md#L40", "src/a.rs#L10-20"]);
    assert_eq!(refs(&given), Ok(strings(&["src/a.rs#L10-20", "docs:specs/pdf.md#L40"])));
    assert_eq!(
        message(refs(&strings(&["a\nb"]))),
        Some((
            Code::Argument,
            "a ref is one line: pass each ref on its own, like --refs src/a.rs#L10-20".to_owned()
        ))
    );
}

#[test]
fn a_priority_lies_between_high_and_low() {
    for value in HIGHEST_PRIORITY..=LOWEST_PRIORITY {
        assert_eq!(priority(value), Ok(value));
    }
    assert_eq!(DEFAULT_PRIORITY, 2);
    for value in [0, 4, -1] {
        assert_eq!(
            message(priority(value)),
            Some((
                Code::Argument,
                format!("priority {value} is outside 1 to 3: use 1 (high), 2 or 3 (low)")
            ))
        );
    }
}

#[test]
fn every_field_has_its_name_and_only_three_are_content() {
    assert_eq!(
        FIELDS.map(Field::name),
        ["title", "body", "criterion", "area", "tags", "refs", "priority", "to"]
    );
    let content: Vec<Field> = FIELDS.into_iter().filter(|field| field.content()).collect();
    assert_eq!(content, [Field::Title, Field::Body, Field::Criterion]);
    assert_eq!(Field::Recipient.to_string(), "to");
}

fn opens(kind: Kind, field: Field) -> bool {
    match (kind, field) {
        (Kind::Summary, Field::Area) => false,
        (Kind::Goal | Kind::Task | Kind::Question, _) | (Kind::Hypothesis, Field::Criterion) => true,
        _ => !field.content(),
    }
}

#[test]
fn every_field_of_every_kind_changes_as_the_kind_allows() {
    for kind in KINDS {
        for field in FIELDS {
            let node = Node::new(&format!("{}-1", kind.prefix()), kind, "a node");
            let found = changeable(&node, field);
            assert_eq!(found.is_ok(), opens(kind, field), "{kind} {field}");
            assert!(found.err().is_none_or(|failure| failure.code == Code::Refused));
        }
    }
}

#[test]
fn a_hypothesis_takes_its_criterion_once() {
    let empty = Node::new("hy-1", Kind::Hypothesis, "Spans need ruling lines");
    let set = Node {
        criterion: "a table without lines".to_owned(),
        ..empty.clone()
    };
    assert_eq!(changeable(&empty, Field::Criterion), Ok(()));
    assert_eq!(
        message(changeable(&set, Field::Criterion)),
        Some((
            Code::Refused,
            "hy-1 has its criterion already, and it is set once: add a new hypothesis to test another way".to_owned()
        ))
    );
    assert_eq!(
        message(changeable(&empty, Field::Title)).map(|(_, text)| text),
        Some("hy-1 is a hypothesis, whose title stays: add a new hypothesis with --link relates:hy-1".to_owned())
    );
}

#[test]
fn knowledge_and_hints_keep_their_content_and_say_how_to_replace_it() {
    let finding = Node::new("f-1", Kind::Finding, "a finding");
    let hint = Node::new("h-1", Kind::Hint, "a hint");
    let summary = Node::new("s-1", Kind::Summary, "a summary");
    assert_eq!(
        message(changeable(&finding, Field::Body)).map(|(_, text)| text),
        Some("f-1 is a finding, whose body stays: add a new finding with --supersedes f-1".to_owned())
    );
    assert_eq!(
        message(changeable(&hint, Field::Title)).map(|(_, text)| text),
        Some("h-1 is a hint, whose title stays: add a new hint and update h-1 --status expired".to_owned())
    );
    assert_eq!(
        message(changeable(&summary, Field::Area)).map(|(_, text)| text),
        Some("s-1 is a summary, whose area is fixed: add a summary in the other area".to_owned())
    );
}

#[test]
fn a_node_no_longer_current_is_sent_to_add_a_new_one() {
    let retracted = Node {
        status: Status::Retracted,
        ..Node::new("f-1", Kind::Finding, "a finding")
    };
    let expired = Node {
        status: Status::Expired,
        ..Node::new("h-1", Kind::Hint, "a hint")
    };
    assert_eq!(
        message(changeable(&retracted, Field::Title)).map(|(_, text)| text),
        Some("f-1 is retracted, and the title of a finding stays: add a new finding instead".to_owned())
    );
    assert_eq!(
        message(changeable(&expired, Field::Body)).map(|(_, text)| text),
        Some("h-1 is expired, and the body of a hint stays: add a new hint instead".to_owned())
    );
}

#[test]
fn a_hint_takes_its_first_line_as_title_and_the_rest_as_body() {
    assert_eq!(
        hint_text("  Look at the parser first\r\nIt breaks on merged cells.\n\nSee t-9k2.  "),
        Ok((
            "Look at the parser first".to_owned(),
            "It breaks on merged cells.\n\nSee t-9k2.".to_owned()
        ))
    );
    assert_eq!(
        hint_text("Keep answers short"),
        Ok(("Keep answers short".to_owned(), String::new()))
    );
}

#[test]
fn a_hint_whose_first_line_is_long_is_cut_and_kept_whole_in_the_body() {
    let long = format!("{} tail", "word ".repeat(30));
    let (cut, body) = hint_text(&long).unwrap_or_default();
    assert_eq!(cut.chars().count(), MOST_TITLE_CHARS - 1);
    assert_eq!(cut, "word ".repeat(24).trim_end());
    assert_eq!(body, long);
    assert_eq!(message(hint_text(" \n ")).map(|(code, _)| code), Some(Code::Argument));
}

#[test]
fn a_recipient_is_a_known_name_or_one_word_and_else_refused_with_the_known_ones() {
    let known = strings(&["a", "all", "human", "two words"]);
    assert_eq!(recipient(" human ", &known), Ok("human".to_owned()));
    assert_eq!(recipient("two words", &known), Ok("two words".to_owned()));
    assert_eq!(recipient("zed", &known), Ok("zed".to_owned()));
    let refused = "\"new agent\" is no agent's name: send it to one of a, all, human, two words, or to an agent yet to \
                   call by its HYPHA_AGENT";
    assert_eq!(
        message(recipient("new agent", &known)),
        Some((Code::Argument, refused.to_owned()))
    );
    assert_eq!(
        message(recipient(" ", &known)).map(|(code, _)| code),
        Some(Code::Argument)
    );
}

#[test]
fn a_recipient_that_has_not_called_yet_is_named_with_the_fix() {
    let known = strings(&["a", "all", "human"]);
    let to = |name: &str| Node {
        recipient: name.to_owned(),
        ..Node::new("h-2m1q", Kind::Hint, "Look at the parser first")
    };
    assert_eq!(awaited(&to("a"), &known), None);
    assert_eq!(awaited(&to(""), &known), None);
    assert_eq!(
        awaited(&to("zed"), &known).as_deref(),
        Some(
            "zed has not called yet: it gets h-2m1q when it first calls, or hypha update h-2m1q --to <name> sends it to one of a, all, human"
        )
    );
}

#[test]
fn all_is_no_name_to_act_under() {
    assert_eq!(caller("a"), Ok(()));
    assert_eq!(caller("human"), Ok(()));
    assert_eq!(
        message(caller("all")),
        Some((
            Code::Argument,
            "all is reserved for hints to every agent: set HYPHA_AGENT to another name".to_owned()
        ))
    );
}

#[test]
fn only_its_recipient_acknowledges_a_hint() {
    let to = |name: &str| Node {
        recipient: name.to_owned(),
        ..Node::new("h-2m1q", Kind::Hint, "Look at the parser first")
    };
    assert_eq!(acknowledging(&to("a"), Status::Acknowledged, "a"), Ok(()));
    assert_eq!(acknowledging(&to("a"), Status::Expired, "b"), Ok(()));
    assert_eq!(
        message(acknowledging(&to("a"), Status::Acknowledged, "b")),
        Some((
            Code::Refused,
            "h-2m1q goes to a, and only a acknowledges it: to end it, hypha update h-2m1q --status expired".to_owned()
        ))
    );
    assert_eq!(
        message(acknowledging(&to("all"), Status::Acknowledged, "b")),
        Some((
            Code::Refused,
            "h-2m1q goes to every agent, and none acknowledges it: to end it, hypha update h-2m1q --status expired"
                .to_owned()
        ))
    );
}

#[test]
fn an_area_lies_within_itself_and_its_parents_only() {
    assert!(within("ingest/pdf", "ingest"));
    assert!(within("ingest", "ingest"));
    assert!(!within("ingestion", "ingest"));
    assert!(!within("ingest", "ingest/pdf"));
    assert!(!within("ingest", ""));
}
