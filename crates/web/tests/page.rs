use std::collections::BTreeSet;
use std::error::Error;
use std::fs;
use std::path::Path;

use hypha_web::{CALLS, CSS, HTML, ICON, INDEX, PAGES, SCRIPT, SCRIPTS, SHELL, STYLE, SVG};

const TYPES: &str = "types.d.ts";

#[test]
fn every_file_of_the_page_but_its_types_is_served() -> Result<(), Box<dyn Error>> {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("page");
    let mut files = BTreeSet::new();
    for entry in fs::read_dir(folder)? {
        let entry = entry?;
        if entry.file_type()?.is_file() {
            files.insert(entry.file_name().to_string_lossy().into_owned());
        }
    }
    assert!(
        files.remove(TYPES),
        "page/{TYPES} declares the JSON the page reads: keep it"
    );
    let served: BTreeSet<String> = PAGES
        .iter()
        .map(|(path, ..)| match path.trim_start_matches('/') {
            "" => "index.html".to_owned(),
            name => name.to_owned(),
        })
        .collect();
    assert_eq!(files, served);
    Ok(())
}

#[test]
fn the_page_loads_its_entry_module_its_style_and_its_icon_and_every_module_is_served() {
    assert!(INDEX.contains("<script type=\"module\" src=\"main.js\"></script>"));
    assert!(INDEX.contains("<link rel=\"stylesheet\" href=\"style.css\">"));
    for sheet in [
        "shell.css",
        "lists.css",
        "agents.css",
        "node.css",
        "board.css",
        "dock.css",
        "flow.css",
        "wires.css",
    ] {
        assert!(
            INDEX.contains(&format!("<link rel=\"stylesheet\" href=\"{sheet}\">")),
            "{sheet}"
        );
    }
    assert!(INDEX.contains("<link rel=\"icon\" href=\"icon.svg\" type=\"image/svg+xml\">"));
    assert!(STYLE.contains("prefers-color-scheme: dark"));
    assert!(
        SHELL.contains("prefers-reduced-motion: reduce"),
        "a change of layout is never animated for a reader who asked for less motion"
    );
    assert!(ICON.starts_with("<svg xmlns=\"http://www.w3.org/2000/svg\""));
    let kinds: Vec<&str> = PAGES.iter().map(|(_, kind, _)| *kind).collect();
    assert_eq!(kinds.first(), Some(&HTML));
    assert_eq!(kinds.iter().rev().take(2).collect::<Vec<_>>(), [&SVG, &CSS]);
    let served: BTreeSet<&str> = PAGES
        .iter()
        .filter(|(_, kind, _)| *kind == SCRIPT)
        .map(|(path, ..)| path.trim_start_matches('/'))
        .collect();
    let imported: BTreeSet<&str> = SCRIPTS
        .iter()
        .flat_map(|script| script.split(" from './").skip(1))
        .filter_map(|rest| rest.split_once('\'').map(|(module, _)| module))
        .chain(["main.js"])
        .collect();
    assert_eq!(imported, served);
}

#[test]
fn the_scripts_call_every_call_the_view_answers_and_no_other() {
    let called: BTreeSet<&str> = SCRIPTS
        .iter()
        .flat_map(|script| script.split('\''))
        .filter(|piece| piece.starts_with("/api/"))
        .collect();
    let answered: BTreeSet<&str> = CALLS.into_iter().collect();
    assert_eq!(called, answered);
}

#[test]
fn the_scripts_write_text_and_never_markup() {
    for script in SCRIPTS {
        for writer in [
            "innerHTML",
            "outerHTML",
            "insertAdjacentHTML",
            "document.write",
            "eval(",
            "new Function",
        ] {
            assert!(
                !script.contains(writer),
                "a page script uses {writer}: build nodes with el(...) and text"
            );
        }
    }
}
