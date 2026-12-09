mod acts;
mod common;

use std::error::Error;

use acts::{act, added, stored};
use common::{NOW, claim, named, project, seed};
use hypha_app::{Arguments, FIND, Setting};
use hypha_domain::answers::Code;
use hypha_domain::kinds::Kind;
use hypha_domain::relations::Relation;
use hypha_domain::render::found::{MOST_FOUND, MOST_LIMIT, NOTHING_FOUND, PARTIAL};
use hypha_domain::statuses::Status;
use hypha_domain::values::{Checkpoint, Link, Node};
use hypha_store::{find, write};

fn ids(answer: &str) -> Vec<String> {
    answer
        .lines()
        .skip(1)
        .take_while(|line| !line.starts_with("SINCE"))
        .filter_map(|line| line.split_whitespace().next())
        .filter(|word| word.contains('-'))
        .map(str::to_owned)
        .collect()
}

fn found(setting: &Setting, arguments: Arguments) -> Result<Vec<String>, Box<dyn Error>> {
    Ok(ids(&act(&FIND, &named(setting, "a", NOW), arguments)?))
}

fn by(name: &str, value: &str) -> Arguments {
    Arguments::default().with(name, value)
}

fn graph(setting: &Setting) -> Result<(), Box<dyn Error>> {
    let nodes = [
        (Node::new("g-0001", Kind::Goal, "Tables reach the warehouse"), "human"),
        (Node::new("t-0001", Kind::Task, "Parse tables"), "human"),
        (Node::new("t-0002", Kind::Task, "Parse pdf tables"), "a"),
        (Node::new("t-0003", Kind::Task, "Score tables"), "human"),
        (Node::new("q-0001", Kind::Question, "Which parser?"), "a"),
        (Node::new("f-0001", Kind::Finding, "Spans need ruling lines"), "b"),
    ];
    for (node, author) in nodes {
        let placed = Node {
            area: match node.id.as_str() {
                "t-0001" | "f-0001" => "ingest".to_owned(),
                "t-0002" => "ingest/pdf".to_owned(),
                _ => String::new(),
            },
            recipient: if node.kind == Kind::Question {
                "human".to_owned()
            } else {
                String::new()
            },
            status: if node.id == "t-0003" {
                Status::Dropped
            } else {
                node.status
            },
            ..node
        };
        seed(setting, placed, author)?;
    }
    claim(setting, "t-0001", "b", 0, NOW + 600)?;
    let checkpoint = Checkpoint {
        task: "t-0001".to_owned(),
        seq: 7,
        at: NOW - 600,
        agent: "b".to_owned(),
        done: "parsed".to_owned(),
        remaining: String::new(),
        decisions: String::new(),
        uncertain: String::new(),
        late: false,
    };
    let site = find(&setting.directory)?;
    write(&site, |ledger| {
        ledger.insert_link(&Link::new("f-0001", Relation::DerivedFrom, "t-0001"))?;
        ledger.insert_checkpoint(&checkpoint)
    })?;
    Ok(())
}

#[test]
fn filters_narrow_by_kind_status_area_owner_author_recipient_link_and_since() -> Result<(), Box<dyn Error>> {
    let setting = project("filters")?;
    graph(&setting)?;
    let cases = [
        (by("kind", "task"), vec!["t-0003", "t-0002", "t-0001"]),
        (by("status", "open"), vec!["q-0001", "t-0002", "g-0001"]),
        (by("kind", "task").with("status", "claimed"), vec!["t-0001"]),
        (by("area", "Ingest/"), vec!["f-0001", "t-0002", "t-0001"]),
        (by("owner", "b"), vec!["t-0001"]),
        (by("author", "a"), vec!["q-0001", "t-0002"]),
        (by("to", "human"), vec!["q-0001"]),
        (by("linked", "t-0001").with("relation", "derived_from"), vec!["f-0001"]),
        (by("relation", "derived_from"), vec!["f-0001", "t-0001"]),
        (Arguments::default().with("since", 5_i64), vec!["f-0001"]),
    ];
    for (arguments, expected) in cases {
        let shown = format!("{arguments:?}");
        assert_eq!(found(&setting, arguments)?, expected, "{shown}");
    }
    let quiet = stored(&setting, "q-0001")?.created_seq;
    assert_eq!(found(&setting, Arguments::default().with("since", quiet))?, ["f-0001"]);
    Ok(())
}

#[test]
fn words_match_as_prefixes_and_some_words_are_offered_when_not_all_match() -> Result<(), Box<dyn Error>> {
    let setting = project("words")?;
    graph(&setting)?;
    let mut parsing = found(&setting, by("text", "pars"))?;
    parsing.sort();
    assert_eq!(parsing, ["q-0001", "t-0001", "t-0002"]);
    assert_eq!(
        found(&setting, by("text", "pars").with("kind", "question"))?,
        ["q-0001"]
    );
    let call = named(&setting, "a", NOW);
    let partial = act(&FIND, &call, by("text", "ruling zebra"))?;
    assert!(partial.starts_with(&format!(
        "{PARTIAL}\nf-0001 finding stated ingest \"Spans need ruling lines\""
    )));
    let none = act(&FIND, &call, by("text", "zebra"))?;
    assert!(none.starts_with(&format!("{NOTHING_FOUND}\nSINCE YOUR LAST CALL")));
    Ok(())
}

#[test]
fn a_claimed_task_shows_its_checkpoint_and_a_finding_without_evidence_is_marked() -> Result<(), Box<dyn Error>> {
    let setting = project("markers")?;
    graph(&setting)?;
    let answer = act(&FIND, &named(&setting, "a", NOW), by("area", "ingest"))?;
    assert!(answer.starts_with(
        "found 3 nodes\nf-0001 finding stated ingest \"Spans need ruling lines\" [no evidence]\nt-0002 task open \
         ingest/pdf \"Parse pdf tables\"\nt-0001 task claimed ingest \"Parse tables\" [claimed by b, 10 min left] \
         [checkpoint 10 min ago]\n"
    ));
    Ok(())
}

#[test]
fn the_limit_cuts_the_list_and_says_how_to_see_more() -> Result<(), Box<dyn Error>> {
    let setting = project("limits")?;
    for place in 0..25 {
        seed(
            &setting,
            Node::new(&format!("t-{place:04}"), Kind::Task, "A task"),
            "human",
        )?;
    }
    let call = named(&setting, "a", NOW);
    let all = act(&FIND, &call, by("kind", "task"))?;
    assert_eq!(ids(&all).len(), MOST_FOUND);
    assert!(all.starts_with("found 25 nodes\nt-0024 task open \"A task\"\n"));
    assert!(all.contains("\n5 more: find again with --limit up to 100, or with more filters\n"));
    let three = act(&FIND, &call, by("kind", "task").with("limit", 3_i64))?;
    assert_eq!(ids(&three), ["t-0024", "t-0023", "t-0022"]);
    assert!(three.contains("\n22 more: "));
    let most = act(&FIND, &call, by("kind", "task").with("limit", 500_i64))?;
    assert_eq!(ids(&most).len(), 25);
    let made = added(
        &named(&setting, "human", NOW),
        "task",
        "Another task",
        Arguments::default().with("criterion", "it is found"),
    )?;
    assert_eq!(found(&setting, by("kind", "task").with("limit", 1_i64))?, [made]);
    Ok(())
}

#[test]
fn the_limit_says_its_default_and_its_most() {
    let limit = FIND
        .parameters
        .iter()
        .find(|parameter| parameter.name == "limit")
        .map(|parameter| parameter.summary);
    let expected = format!("how many to list: {MOST_FOUND} unless given, at most {MOST_LIMIT}");
    assert_eq!(limit, Some(expected.as_str()));
}

#[test]
fn a_status_no_node_or_kind_has_is_refused() -> Result<(), Box<dyn Error>> {
    let setting = project("statuses")?;
    let call = named(&setting, "a", NOW);
    let unknown = act(&FIND, &call, by("status", "ready")).err();
    assert_eq!(unknown.map(|failure| failure.code), Some(Code::Argument));
    let lacking = act(&FIND, &call, by("kind", "goal").with("status", "claimed")).err();
    assert_eq!(
        lacking.map(|failure| failure.message.lines().next().map(str::to_owned)),
        Some(Some(
            "a goal has no status claimed: use one of open, met, dropped, later".to_owned()
        ))
    );
    let area = act(&FIND, &call, by("area", "in gest")).err();
    assert_eq!(area.map(|failure| failure.code), Some(Code::Argument));
    Ok(())
}
