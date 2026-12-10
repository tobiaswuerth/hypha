mod common;

use common::{manifest, member, problems, sound};
use xtask::effects::{EFFECTS, named};
use xtask::sources::{MOST_LINES, SPLIT, SPLIT_PAGE};
use xtask::workspace::{Source, Workspace};

fn app(path: &str, text: &str) -> Vec<String> {
    problems(&sound(&[(path, text)], &[]))
}

#[test]
fn plain_code_has_no_violation() {
    let code = "use core::time::Duration;\npub struct Span {\n    pub length: Duration,\n}\n";
    assert_eq!(app("src/lib.rs", code), Vec::<String>::new());
}

#[test]
fn a_comment_is_named_with_its_line_in_code_and_in_tests() {
    assert_eq!(
        app("src/lib.rs", "pub const ONE: u8 = 1;\n// one\n"),
        ["crates/app/src/lib.rs:2: holds a comment: say it with a name, a type or a test"]
    );
    assert_eq!(app("tests/one.rs", "/* one */\n").len(), 1);
}

#[test]
fn a_file_is_no_longer_than_the_most_lines() {
    assert_eq!(
        app("src/lib.rs", &"pub const ONE: u8 = 1;\n".repeat(MOST_LINES)),
        Vec::<String>::new()
    );
    let found = app("src/lib.rs", &"\n".repeat(MOST_LINES + 1));
    assert_eq!(
        found,
        ["crates/app/src/lib.rs:1: has 401 lines, more than 400: split it by what it is for"]
    );
}

#[test]
fn a_file_of_the_page_is_no_longer_than_the_most_lines_and_is_told_where_to_name_its_parts() {
    let page = |path: &str, text: String| Source {
        path: format!("crates/web/page/{path}"),
        text,
    };
    let workspace = Workspace {
        pages: vec![
            page("app.js", "const one = 1;\n".repeat(MOST_LINES)),
            page("board.css", "\n".repeat(MOST_LINES + 1)),
            page("tests/fake.js", "one();\n".repeat(MOST_LINES + 2)),
        ],
        ..sound(&[], &[])
    };
    assert_eq!(
        problems(&workspace),
        [
            format!("crates/web/page/board.css:1: has 401 lines, more than 400: {SPLIT_PAGE}"),
            format!("crates/web/page/tests/fake.js:1: has 402 lines, more than 400: {SPLIT_PAGE}"),
        ]
    );
    assert!(SPLIT_PAGE.starts_with(SPLIT));
}

#[test]
fn no_check_is_silenced_in_code_or_in_tests() {
    for silencing in [
        "#[allow(dead_code)]",
        "#![allow(clippy::panic)]",
        "#[expect(unused)]",
        "#![expect(unused)]",
        "#![warn(warnings, clippy::indexing_slicing)]",
        "#[warn(clippy::pedantic)]",
    ] {
        let found = app("tests/one.rs", &format!("\n{silencing}\nconst ONE: u8 = 1;\n"));
        assert_eq!(
            found,
            ["crates/app/tests/one.rs:2: silences a check: change the code, or ask the maintainer"]
        );
    }
    assert_eq!(
        app("src/lib.rs", "pub const ALLOW: &str = \"#[allow(dead_code)]\";\n"),
        Vec::<String>::new()
    );
}

#[test]
fn a_silencing_attribute_over_several_lines_is_named_at_its_start() {
    for silencing in [
        "#[cfg_attr(\n    test,\n    allow(dead_code)\n)]",
        "#[allow(\n    dead_code\n)]",
        "#[allow\n(dead_code)]",
        "#[expect ( dead_code )]",
        "# [ allow ( dead_code ) ]",
        "#\n[allow(dead_code)]",
    ] {
        let found = app("tests/one.rs", &format!("\n{silencing}\nconst ONE: u8 = 1;\n"));
        assert_eq!(
            found,
            ["crates/app/tests/one.rs:2: silences a check: change the code, or ask the maintainer"],
            "{silencing}"
        );
    }
}

#[test]
fn a_doc_attribute_is_a_comment_and_one_that_hides_is_not() {
    for documented in [
        "#[doc = \"One\"]",
        "#![doc = include_str!(\"../README.md\")]",
        "#[cfg_attr(docsrs, doc = \"One\")]",
        "#[doc =\n    \"One\"\n]",
    ] {
        let found = app("src/lib.rs", &format!("{documented}\npub const ONE: u8 = 1;\n"));
        assert_eq!(
            found,
            ["crates/app/src/lib.rs:1: holds a comment: say it with a name, a type or a test"],
            "{documented}"
        );
    }
    assert_eq!(
        app("src/lib.rs", "#[doc(hidden)]\npub const ONE: u8 = 1;\n"),
        Vec::<String>::new()
    );
}

#[test]
fn a_test_marked_over_several_lines_is_named_too() {
    let found = app("src/lib.rs", "#[cfg(\n    test\n)]\nmod tests {}\n");
    assert_eq!(found.len(), 1, "{found:?}");
}
#[test]
fn tests_live_outside_the_code() {
    for marked in ["#[cfg(test)]\nmod tests {}\n", "#[test]\nfn one() {}\n"] {
        let found = app("src/lib.rs", marked);
        assert_eq!(found.len(), 1, "{found:?}");
        assert!(
            found
                .first()
                .is_some_and(|one| one.starts_with("crates/app/src/lib.rs:1: tests beside the code: "))
        );
        assert_eq!(app("tests/one.rs", marked), Vec::<String>::new());
    }
}

#[test]
fn no_value_lives_for_the_whole_process() {
    for kept in [
        "static COUNT: u8 = 1;",
        "pub static COUNT: u8 = 1;",
        "    pub(crate) static mut COUNT: u8 = 1;",
    ] {
        let found = app("src/lib.rs", &format!("{kept}\n"));
        assert_eq!(found.len(), 1, "{found:?}");
        assert!(
            found
                .first()
                .is_some_and(|one| one.starts_with("crates/app/src/lib.rs:1: keeps state for the whole process: "))
        );
    }
    assert_eq!(app("src/lib.rs", "thread_local! {}\n").len(), 1);
    assert_eq!(
        app("src/lib.rs", "pub const NAME: &'static str = \"static\";\n"),
        Vec::<String>::new()
    );
}

#[test]
fn an_effect_away_from_its_home_is_named_with_the_home() {
    assert_eq!(
        app("src/lib.rs", "\nuse std::fs;\n"),
        [
            "crates/app/src/lib.rs:2: std::fs touches the disk, which only crates/store/ may do: \
             take the value as a parameter"
        ]
    );
    assert_eq!(
        app(
            "src/lib.rs",
            "pub fn open() {\n    std::net::TcpListener::bind(\"[::1]:0\").ok();\n}\n"
        ),
        [
            "crates/app/src/lib.rs:2: std::net opens the network, which only crates/web/ may do: take the value as a parameter"
        ]
    );
    assert_eq!(
        problems(&sound(&[], &[("src/lib.rs", "use std::fs;\n")])),
        Vec::<String>::new()
    );
    assert_eq!(app("tests/one.rs", "use std::fs;\n"), Vec::<String>::new());
}

#[test]
fn a_call_that_touches_the_disk_is_an_effect_too() {
    let found = app(
        "src/lib.rs",
        "pub fn there(path: &std::path::Path) -> bool {\n    path.exists()\n}\n",
    );
    assert_eq!(found.len(), 1, "{found:?}");
    assert!(
        found
            .first()
            .is_some_and(|one| one.starts_with("crates/app/src/lib.rs:2: .exists() touches the disk, "))
    );
}

#[test]
fn every_module_of_a_group_is_seen() {
    let grouped = "use std::{\n    env,\n    io::{self, Write},\n    path::Path,\n};\nuse std::process::ExitCode;\n\
                   use tokio::{fs, runtime};\n";
    let found: Vec<(usize, String)> = [
        (1, "std::env"),
        (1, "std::io"),
        (1, "std::path"),
        (6, "std::process"),
        (7, "tokio::fs"),
        (7, "tokio::runtime"),
    ]
    .map(|(line, module)| (line, module.to_owned()))
    .into();
    assert_eq!(named(grouped), found);
    assert_eq!(app("src/lib.rs", grouped).len(), 4);
}

#[test]
fn a_name_after_a_path_is_no_module() {
    let fields = "use std::path::Path;\npub struct Span {\n    pub path: u8,\n    pub time: u8,\n    pub fs: u8,\n}\n";
    assert_eq!(named(fields), [(1, "std::path".to_owned())]);
    assert_eq!(app("src/lib.rs", fields), Vec::<String>::new());
}

#[test]
fn what_never_ships_may_reach_anything() {
    let uses: Vec<&str> = EFFECTS.iter().flat_map(|effect| effect.uses).copied().collect();
    let lines: Vec<String> = uses
        .iter()
        .map(|used| {
            if used.contains("::") {
                format!("use {used};")
            } else if used.starts_with('.') {
                format!("let one = place{used};")
            } else {
                format!("let one = {used}::new();")
            }
        })
        .collect();
    let reaching = format!("{}\n", lines.join("\n"));
    let reaching = reaching.as_str();
    let mut workspace = sound(&[], &[]);
    workspace.manifest = workspace
        .manifest
        .replace("\"crates/store\"]", "\"crates/store\", \"crates/testkit\", \"xtask\"]");
    workspace.manifest.push_str("hypha-testkit = []\nxtask = []\n");
    workspace.members.push(member(
        "crates/testkit",
        manifest("hypha-testkit", ""),
        &[("src/lib.rs", reaching)],
    ));
    workspace
        .members
        .push(member("xtask", manifest("xtask", ""), &[("src/lib.rs", reaching)]));
    assert_eq!(problems(&workspace), Vec::<String>::new());
    let found = app("src/lib.rs", reaching);
    assert_eq!(found.len(), uses.len(), "{found:?}");
    assert!(
        uses.iter()
            .all(|used| found.iter().any(|one| one.contains(&format!(": {used} ")))),
        "{found:?}"
    );
}

#[test]
fn a_type_has_a_name_of_its_own_in_the_whole_workspace() {
    let one = "pub struct Site;\nimpl Iterator for Site {\n    type Item = u8;\n}\n";
    let other = "pub(crate) enum Site {}\nimpl Iterator for Other {\n    type Item = u8;\n}\nunion Other {}\n";
    assert_eq!(
        problems(&sound(&[("src/lib.rs", one)], &[("src/lib.rs", other)])),
        [
            "crates/store/src/lib.rs:1: Site is declared in crates/app/src/lib.rs:1 too: \
             give each type a name of its own"
        ]
    );
    assert_eq!(
        problems(&sound(&[("tests/one.rs", one)], &[("tests/one.rs", other)])),
        Vec::<String>::new()
    );
}
