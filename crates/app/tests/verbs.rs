use std::collections::BTreeSet;
use std::error::Error;
use std::path::PathBuf;

use hypha_app::{
    ADD, Arguments, CHECKPOINT, CLI_LEASE_SECONDS, CONCLUDE, Call, DRIVE, FIND, Form, Given, HINT, HUMAN, INIT, MCP,
    NEXT, ORIENT, Opening, PLAYBOOK, POLICY, Parameter, REVIEW, SHOW, STATUS, STOP, Setting, Tail, UPDATE, VERBS, Verb,
    verb,
};
use hypha_domain::fields::MOST_TITLE_CHARS;
use hypha_domain::ids::ID_CHARS;
use hypha_domain::kinds::KINDS;

fn setting(agent: Option<&str>) -> Setting {
    Setting {
        directory: PathBuf::from("/work/project"),
        agent: agent.map(str::to_owned),
        role: None,
        lease: CLI_LEASE_SECONDS,
        run_end: None,
        home: PathBuf::new(),
    }
}

#[test]
fn the_table_lists_each_verb_once_with_how_it_opens_and_tails() {
    let names: BTreeSet<&str> = VERBS.iter().map(|verb| verb.name).collect();
    assert_eq!(names.len(), VERBS.len());
    assert!(!names.contains(MCP));
    assert_eq!(
        (INIT.opening, INIT.tail, INIT.agents),
        (Opening::Create, Tail::Without, false)
    );
    assert_eq!(
        (ORIENT.opening, ORIENT.tail, ORIENT.agents),
        (Opening::Find, Tail::Inline, true)
    );
    for verb in [NEXT, SHOW, FIND, ADD, UPDATE, CHECKPOINT, CONCLUDE, REVIEW] {
        assert_eq!(
            (verb.opening, verb.tail, verb.agents),
            (Opening::Find, Tail::Appended, true),
            "{}",
            verb.name
        );
    }
    assert_eq!(
        (STATUS.opening, STATUS.tail, STATUS.agents),
        (Opening::Find, Tail::Inline, false)
    );
    for verb in [HINT, DRIVE, POLICY, PLAYBOOK, STOP] {
        assert_eq!(
            (verb.opening, verb.tail, verb.agents),
            (Opening::Find, Tail::Without, false),
            "{}",
            verb.name
        );
    }
}

#[test]
fn a_verb_is_found_by_its_name_and_only_the_verbs_of_the_table_are_found() {
    assert_eq!(VERBS.len(), 16);
    for each in VERBS {
        assert_eq!(verb(each.name).map(|found| found.name), Some(each.name));
    }
    assert!(verb(MCP).is_none());
}

#[test]
fn only_init_status_hint_drive_policy_playbook_and_stop_are_kept_from_agents() {
    let alone: Vec<&str> = VERBS.iter().filter(|verb| !verb.agents).map(|verb| verb.name).collect();
    assert_eq!(
        alone,
        [
            INIT.name,
            STATUS.name,
            HINT.name,
            DRIVE.name,
            POLICY.name,
            PLAYBOOK.name,
            STOP.name
        ]
    );
}

#[test]
fn only_the_verbs_that_write_for_a_claim_salvage_a_refused_call() {
    let salvaging: Vec<&str> = VERBS
        .iter()
        .filter(|verb| verb.salvage.is_some())
        .map(|verb| verb.name)
        .collect();
    assert_eq!(salvaging, [CHECKPOINT.name, CONCLUDE.name]);
}

#[test]
fn a_verb_lists_its_positional_parameters_first_and_each_name_once() {
    for verb in VERBS {
        let mut rest = verb.parameters.iter().skip_while(|parameter| parameter.positional);
        assert!(rest.all(|parameter| !parameter.positional), "{}", verb.name);
        let unique: BTreeSet<&str> = verb.parameters.iter().map(|parameter| parameter.name).collect();
        assert_eq!(unique.len(), verb.parameters.len(), "{}", verb.name);
    }
}

#[test]
fn parameters_are_built_by_form_and_marked_positional_or_required() {
    let choices: &'static [&'static str] = &["goal", "task"];
    let built = [
        Parameter::text("id", "the node").positional().required(),
        Parameter::number("count", "how many"),
        Parameter::flag("claim", "take it"),
        Parameter::list("refs", "pointers"),
        Parameter::choice("kind", "what", choices),
    ];
    let forms = built.map(|parameter| parameter.form);
    assert_eq!(
        forms,
        [Form::Text, Form::Number, Form::Flag, Form::List, Form::Choice(choices)]
    );
    let id = Parameter {
        name: "id",
        summary: "the node",
        form: Form::Text,
        positional: true,
        required: true,
    };
    assert_eq!(built.first(), Some(&id));
    assert!(
        built
            .iter()
            .skip(1)
            .all(|parameter| !parameter.positional && !parameter.required)
    );
}

#[test]
fn a_command_line_call_without_a_name_acts_as_the_human_in_no_session() {
    let call = Call::new(setting(None), 50, 7, Arguments::default());
    assert_eq!((call.actor.as_str(), call.named, call.session), (HUMAN, false, 0));
    assert_eq!((call.now, call.entropy), (50, 7));
    let named = Call::new(setting(Some("a")), 50, 7, Arguments::default());
    assert_eq!((named.actor.as_str(), named.named), ("a", true));
}

#[test]
fn a_served_call_keeps_its_name_or_takes_the_nickname() {
    let unnamed = Call::new(setting(None), 50, 7, Arguments::default()).in_session(9, "amber-fox-7k2q");
    assert_eq!(
        (unnamed.actor.as_str(), unnamed.named, unnamed.session),
        ("amber-fox-7k2q", false, 9)
    );
    let named = Call::new(setting(Some("a")), 50, 7, Arguments::default()).in_session(9, "amber-fox-7k2q");
    assert_eq!((named.actor.as_str(), named.named, named.session), ("a", true, 9));
}

#[test]
fn arguments_are_read_by_their_form() {
    let arguments = Arguments::default()
        .with("id", "t-9k2q")
        .with("title", String::from("Parse"))
        .with("count", 3_i64)
        .with("claim", true)
        .with("refs", vec!["a.rs".to_owned()]);
    assert_eq!(arguments.text("id"), Some("t-9k2q"));
    assert_eq!(arguments.get("title"), Some(&Given::Text("Parse".to_owned())));
    assert_eq!(arguments.number("count"), Some(3));
    assert!(arguments.flag("claim"));
    assert_eq!(arguments.list("refs"), ["a.rs"]);
    assert_eq!((arguments.text("count"), arguments.number("id")), (None, None));
    assert!(!arguments.flag("id"));
    assert_eq!(arguments.list("id"), Vec::<String>::new());
    assert_eq!(
        arguments.names().collect::<Vec<&str>>(),
        ["claim", "count", "id", "refs", "title"]
    );
}

#[test]
fn every_area_parameter_gives_the_neutral_example_topic_subtopic() {
    let areas: Vec<(&str, &str)> = VERBS
        .iter()
        .flat_map(|verb| verb.parameters.iter().map(move |parameter| (verb.name, parameter)))
        .filter(|(_, parameter)| parameter.name == "area")
        .map(|(verb, parameter)| (verb, parameter.summary))
        .collect();
    assert_eq!(areas.len(), 4, "{areas:?}");
    for (verb, summary) in areas {
        assert!(summary.contains("like topic/subtopic"), "{verb} --area: {summary}");
    }
}

#[test]
fn every_id_a_parameter_shows_as_an_example_has_as_many_characters_as_a_minted_one() {
    let prefixes: Vec<&str> = KINDS.iter().map(|kind| kind.prefix()).collect();
    for verb in VERBS {
        for parameter in verb.parameters {
            let words = parameter
                .summary
                .split(|character: char| !character.is_ascii_alphanumeric() && character != '-');
            for word in words {
                let Some((prefix, rest)) = word.split_once('-') else {
                    continue;
                };
                if prefixes.contains(&prefix) && rest.chars().all(|character| character.is_ascii_alphanumeric()) {
                    assert_eq!(rest.len(), ID_CHARS, "{word} in {} --{}", verb.name, parameter.name);
                }
            }
        }
    }
}

fn summary(verb: &Verb, name: &str) -> Option<&'static str> {
    verb.parameters
        .iter()
        .find(|parameter| parameter.name == name)
        .map(|parameter| parameter.summary)
}

#[test]
fn a_parameter_that_takes_a_title_names_its_limit_and_a_link_shows_how_to_answer() -> Result<(), Box<dyn Error>> {
    let limit = MOST_TITLE_CHARS.to_string();
    for (verb, name) in [(&ADD, "title"), (&CONCLUDE, "finding")] {
        let text = summary(verb, name).ok_or(name)?;
        assert!(text.contains(&limit), "{}: {text}", verb.name);
    }
    for verb in [&ADD, &UPDATE] {
        let text = summary(verb, "link").ok_or("link")?;
        assert!(text.contains("\"answers:q-4p1q\""), "{}: {text}", verb.name);
    }
    Ok(())
}
