use std::error::Error;

use hypha_domain::kinds::Kind;
use hypha_domain::statuses::Status;
use hypha_domain::values::Node;
use hypha_store::{Filter, Found, STOP_WORDS, Similar, Site, create, read, words, write};
use hypha_testkit::fresh;
use rusqlite::Connection;

fn site(name: &str, nodes: &[(&str, Kind, &str)]) -> Result<Site, Box<dyn Error>> {
    let site = create(&fresh!(name)?)?;
    write(&site, |ledger| {
        for (id, kind, title) in nodes {
            ledger.insert_node(&Node::new(id, *kind, title))?;
        }
        Ok(())
    })?;
    Ok(site)
}

fn found(site: &Site, text: &str, filter: &Filter) -> Result<(Vec<String>, bool), Box<dyn Error>> {
    let Found { nodes, partial } = read(site, |ledger| ledger.search(text, filter))?;
    Ok((nodes.into_iter().map(|node| node.id).collect(), partial))
}

fn twins(site: &Site, kind: Kind, title: &str) -> Result<Vec<(String, bool)>, Box<dyn Error>> {
    let similar = read(site, |ledger| ledger.similar(kind, title))?;
    Ok(similar
        .into_iter()
        .map(|similar| (similar.node.id, similar.strong))
        .collect())
}

fn intact(site: &Site) -> Result<(), Box<dyn Error>> {
    Connection::open(&site.store)?.execute(
        "INSERT INTO node_text(node_text, rank) VALUES ('integrity-check', 1)",
        [],
    )?;
    Ok(())
}

#[test]
fn words_are_the_lower_case_runs_of_letters_and_digits() {
    assert_eq!(
        words("Parse \"PDF\" files, v2 (fast)!"),
        ["parse", "pdf", "files", "v2", "fast"]
    );
    assert_eq!(words("--- \"\" *"), Vec::<String>::new());
    assert!(STOP_WORDS.contains(&"the"));
}

#[test]
fn a_combining_mark_stays_inside_its_word_and_alone_is_no_word() {
    assert_eq!(
        words("Mu\u{308}ller, cafe\u{301} \u{301} x\u{20d7}"),
        ["mu\u{308}ller", "cafe\u{301}", "x\u{20d7}"]
    );
}

#[test]
fn a_search_finds_nodes_with_every_word_as_a_prefix_best_first() -> Result<(), Box<dyn Error>> {
    let site = site(
        "search",
        &[
            ("t-0001", Kind::Task, "Parse the PDF files of the archive"),
            ("f-0001", Kind::Finding, "PDF parsing fails on scanned pages"),
            ("f-0002", Kind::Finding, "Parsing PDF"),
            ("q-0001", Kind::Question, "Which archive holds the files?"),
        ],
    )?;
    let everything = Filter::default();
    assert_eq!(
        found(&site, "pdf pars", &everything)?,
        (
            vec!["f-0002".to_owned(), "f-0001".to_owned(), "t-0001".to_owned()],
            false
        )
    );
    let findings = Filter {
        kind: Some(Kind::Finding),
        ..Filter::default()
    };
    assert_eq!(found(&site, "PDF", &findings)?.0, ["f-0002", "f-0001"]);
    assert_eq!(found(&site, "archive", &everything)?.0.len(), 2);
    assert_eq!(found(&site, "nothing", &everything)?, (Vec::new(), false));
    assert_eq!(found(&site, "  ", &everything)?, (Vec::new(), false));
    Ok(())
}

#[test]
fn punctuation_quotes_and_query_syntax_in_a_search_are_only_words() -> Result<(), Box<dyn Error>> {
    let site = site(
        "quotes",
        &[("t-0001", Kind::Task, "Read \"quoted\" text: AND, OR (NOT) NEAR*")],
    )?;
    let everything = Filter::default();
    for text in [
        "\"quoted\"",
        "text: AND",
        "OR (NOT",
        "NEAR*",
        "quoted\" OR \"read",
        "-text ^read",
        "{read}: text",
    ] {
        assert_eq!(
            found(&site, text, &everything)?,
            (vec!["t-0001".to_owned()], false),
            "{text}"
        );
    }
    Ok(())
}

#[test]
fn when_no_node_has_every_word_nodes_with_some_are_a_partial_match() -> Result<(), Box<dyn Error>> {
    let site = site(
        "partial",
        &[
            ("t-0001", Kind::Task, "Index the archive"),
            ("t-0002", Kind::Task, "Rotate the logs"),
        ],
    )?;
    let everything = Filter::default();
    let (ids, partial) = found(&site, "archive logs", &everything)?;
    assert!(partial);
    assert_eq!(ids.len(), 2);
    assert_eq!(
        found(&site, "archive cats", &everything)?,
        (vec!["t-0001".to_owned()], true)
    );
    assert_eq!(found(&site, "dogs cats", &everything)?, (Vec::new(), false));
    Ok(())
}

#[test]
fn an_edited_title_is_found_by_its_new_words_and_not_its_old_ones() -> Result<(), Box<dyn Error>> {
    let site = site("edited", &[("t-0001", Kind::Task, "Measure the latency")])?;
    let everything = Filter::default();
    let renamed = Node {
        title: "Measure the throughput".to_owned(),
        body: "with a body that names bandwidth".to_owned(),
        ..Node::new("t-0001", Kind::Task, "")
    };
    write(&site, |ledger| ledger.set_fields(&renamed))?;
    assert_eq!(found(&site, "latency", &everything)?.0, Vec::<String>::new());
    assert_eq!(found(&site, "throughput", &everything)?.0, ["t-0001"]);
    assert_eq!(found(&site, "bandwidth", &everything)?.0, ["t-0001"]);
    write(&site, |ledger| ledger.set_status("t-0001", Status::Dropped, 100))?;
    assert_eq!(found(&site, "throughput", &everything)?.0, ["t-0001"]);
    intact(&site)?;
    Ok(())
}

#[test]
fn similar_titles_share_at_least_half_their_words_and_strong_ones_all_of_them() -> Result<(), Box<dyn Error>> {
    let site = site(
        "similar",
        &[
            ("f-0001", Kind::Finding, "The parser drops empty pages"),
            ("t-0001", Kind::Task, "Fix the parser for empty pages"),
            ("f-0002", Kind::Finding, "Empty archives are skipped"),
            ("f-0003", Kind::Finding, "Latency is fine"),
            ("d-0001", Kind::Decision, "Keep empty pages"),
        ],
    )?;
    let similar = read(&site, |ledger| {
        ledger.similar(Kind::Finding, "The parser drops empty pages")
    })?;
    let seen: Vec<(&str, bool)> = similar
        .iter()
        .map(|similar| (similar.node.id.as_str(), similar.strong))
        .collect();
    assert_eq!(seen, [("f-0001", true), ("t-0001", false), ("d-0001", false)]);
    let task = read(&site, |ledger| ledger.similar(Kind::Task, "parser pages"))?;
    let seen_by_task: Vec<(&str, bool)> = task
        .iter()
        .map(|similar| (similar.node.id.as_str(), similar.strong))
        .collect();
    assert_eq!(seen_by_task.len(), 3);
    assert!(seen_by_task.contains(&("t-0001", true)));
    assert!(seen_by_task.contains(&("f-0001", false)));
    assert!(seen_by_task.contains(&("d-0001", false)));
    for unlike in ["the and of", "unrelated words entirely"] {
        let similar = read(&site, |ledger| ledger.similar(Kind::Finding, unlike))?;
        assert_eq!(similar, Vec::<Similar>::new(), "{unlike}");
    }
    Ok(())
}

#[test]
fn a_title_with_umlauts_and_its_twin_without_them_are_strongly_similar() -> Result<(), Box<dyn Error>> {
    let site = site(
        "umlauts",
        &[
            ("f-0001", Kind::Finding, "Die Übersicht prüft jede Länge"),
            ("f-0002", Kind::Finding, "Die Ubersicht pruft jede Lange"),
            ("f-0003", Kind::Finding, "Latency is fine"),
        ],
    )?;
    let both = vec![("f-0001".to_owned(), true), ("f-0002".to_owned(), true)];
    let mut written = twins(&site, Kind::Finding, "Die Übersicht prüft jede Länge")?;
    written.sort_unstable();
    assert_eq!(written, both);
    let mut plain = twins(&site, Kind::Finding, "die ubersicht pruft jede lange")?;
    plain.sort_unstable();
    assert_eq!(plain, both);
    Ok(())
}

#[test]
fn a_decomposed_accent_and_its_composed_twin_are_strongly_similar() -> Result<(), Box<dyn Error>> {
    let composed = "Caf\u{e9} menu prices rise";
    let decomposed = "Cafe\u{301} menu prices rise";
    let holding_composed = site(
        "composed",
        &[
            ("f-0001", Kind::Finding, composed),
            ("f-0002", Kind::Finding, "Latency is fine"),
        ],
    )?;
    let holding_decomposed = site("decomposed", &[("f-0001", Kind::Finding, decomposed)])?;
    let twin = [("f-0001".to_owned(), true)];
    assert_eq!(twins(&holding_composed, Kind::Finding, decomposed)?, twin);
    assert_eq!(twins(&holding_decomposed, Kind::Finding, composed)?, twin);
    Ok(())
}

#[test]
fn a_mark_decomposed_inside_a_word_and_its_composed_twin_are_strongly_similar() -> Result<(), Box<dyn Error>> {
    let site = site("inside", &[("f-0001", Kind::Finding, "M\u{fc}ller reviews the parser")])?;
    assert_eq!(
        twins(&site, Kind::Finding, "Mu\u{308}ller reviews the parser")?,
        [("f-0001".to_owned(), true)]
    );
    Ok(())
}
