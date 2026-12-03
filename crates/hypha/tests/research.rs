use std::collections::BTreeSet;
use std::error::Error;
use std::fs;
use std::path::{Path, PathBuf};

const RESEARCH: &str = "research.md";
const ENTRY: &str = "\n### ";
const DOI: &str = "https://doi.org/";
const NO_DOI: &str = "(no DOI)";
const BEARING: &str = "**Hypha:**";
const MOST_CHARACTERS: usize = 700;

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn entries(text: &str) -> Vec<&str> {
    text.split(ENTRY).skip(1).collect()
}

fn dois(text: &str) -> Vec<String> {
    text.match_indices(DOI)
        .filter_map(|(at, _)| text.get(at..))
        .map(|rest| {
            rest.chars()
                .take_while(|character| *character != ')' && !character.is_whitespace())
                .collect()
        })
        .collect()
}

fn faults(entry: &str) -> Vec<String> {
    let title = entry.lines().next().unwrap_or_default();
    let mut faults = Vec::new();
    if dois(entry).is_empty() && !entry.contains(NO_DOI) {
        faults.push(format!(
            "{title}: link its DOI as {DOI}10..., or write {NO_DOI} and link the paper"
        ));
    }
    if !entry.contains(BEARING) {
        faults.push(format!(
            "{title}: say in a paragraph that starts {BEARING} what it decided or backs in Hypha"
        ));
    }
    let length = entry.chars().count();
    if length > MOST_CHARACTERS {
        faults.push(format!(
            "{title}: {length} characters, past {MOST_CHARACTERS}: say what the paper is about in one sentence and \
             what it decided in Hypha in one or two more"
        ));
    }
    faults
}

fn repeated(dois: &[String]) -> Vec<String> {
    let mut seen = BTreeSet::new();
    dois.iter().filter(|doi| !seen.insert(doi.as_str())).cloned().collect()
}

#[test]
fn every_paper_in_research_has_its_doi_and_its_bearing_on_hypha_and_stays_short() -> Result<(), Box<dyn Error>> {
    let text = fs::read_to_string(root().join(RESEARCH))?;
    let entries = entries(&text);
    assert!(
        !entries.is_empty(),
        "{RESEARCH} lists no paper: add each as an entry that starts with ###"
    );
    let faults: Vec<String> = entries.iter().flat_map(|entry| faults(entry)).collect();
    assert_eq!(faults, Vec::<String>::new());
    let twice = repeated(&dois(&text));
    assert_eq!(
        twice,
        Vec::<String>::new(),
        "these papers are in {RESEARCH} twice: keep one entry each"
    );
    Ok(())
}

#[test]
fn an_entry_is_told_what_it_lacks() {
    let long = "word ".repeat(150);
    let told = faults(&format!("A paper (Someone, 2020)\n\n{long}"));
    assert_eq!(
        told,
        [
            "A paper (Someone, 2020): link its DOI as https://doi.org/10..., or write (no DOI) and link the paper",
            "A paper (Someone, 2020): say in a paragraph that starts **Hypha:** what it decided or backs in Hypha",
            "A paper (Someone, 2020): 775 characters, past 700: say what the paper is about in one sentence and what \
             it decided in Hypha in one or two more",
        ]
    );
    let sound =
        "B paper (Other, 2021)\n\nIt found a thing. [doi](https://doi.org/10.1/b)\n\n**Hypha:** it decided one.";
    assert_eq!(faults(sound), Vec::<String>::new());
    let unregistered =
        "C paper (Third, 2006)\n\nIt found more. (no DOI) [paper](https://example.org/c)\n\n**Hypha:** it backs one.";
    assert_eq!(faults(unregistered), Vec::<String>::new());
}

#[test]
fn a_paper_listed_twice_is_named() {
    let text = "# R\n\n### A\n[d](https://doi.org/10.1/a)\n\n### B\n[d](https://doi.org/10.1/b)\n\n### A again\n\
                [d](https://doi.org/10.1/a)\n";
    assert_eq!(entries(text).len(), 3);
    assert_eq!(repeated(&dois(text)), ["https://doi.org/10.1/a"]);
}
