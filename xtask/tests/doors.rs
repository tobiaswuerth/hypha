mod common;

use common::{manifest, member, problems, sound};
use xtask::effects::reaches;
use xtask::scan::scan;
use xtask::workspace::Source;

fn app(path: &str, text: &str) -> Vec<String> {
    problems(&sound(&[(path, text)], &[]))
}

fn store(path: &str, text: &str) -> Vec<String> {
    problems(&sound(&[], &[(path, text)]))
}

fn stored(manifest: String) -> Vec<String> {
    let mut workspace = sound(&[], &[]);
    workspace.members.retain(|member| member.folder != "crates/store");
    workspace.members.push(member("crates/store", manifest, &[]));
    problems(&workspace)
}

#[test]
fn a_call_on_a_link_touches_the_disk() {
    for call in [".is_symlink()", ".symlink_metadata()", ".read_link()"] {
        let text = format!("pub fn there(path: &std::path::Path) {{\n    drop(path{call});\n}}\n");
        assert_eq!(
            app("src/lib.rs", &text),
            [format!(
                "crates/app/src/lib.rs:2: {call} touches the disk, which only crates/store/ may do: \
                 take the value as a parameter"
            )]
        );
        assert_eq!(store("src/lib.rs", &text), Vec::<String>::new());
    }
}

#[test]
fn what_one_operating_system_offers_stays_in_the_store() {
    let text = "use std::os::windows::fs::MetadataExt;\n";
    assert_eq!(
        app("src/lib.rs", text),
        [
            "crates/app/src/lib.rs:1: std::os reaches into one operating system, which only crates/store/ may do: \
             take the value as a parameter"
        ]
    );
    assert_eq!(store("src/lib.rs", text), Vec::<String>::new());
}

#[test]
fn tokio_reaches_no_further_than_std() {
    let text = "use tokio::fs;\nuse tokio::{net::TcpListener, process, signal};\n";
    let expected = [
        "crates/store/src/lib.rs:1: tokio::fs touches the disk, which no crate may do: take the value as a parameter",
        "crates/store/src/lib.rs:2: tokio::net opens the network, which only crates/web/ may do: \
         take the value as a parameter",
        "crates/store/src/lib.rs:2: tokio::process starts or ends a process, which no crate may do: \
         take the value as a parameter",
        "crates/store/src/lib.rs:2: tokio::signal waits for a signal, which no crate may do: \
         take the value as a parameter",
    ];
    assert_eq!(store("src/lib.rs", text), expected);
    assert_eq!(
        store("src/lib.rs", "use tokio::runtime::Builder;\n"),
        Vec::<String>::new()
    );
}

#[test]
fn an_attribute_that_names_test_marks_a_test_beside_the_code() {
    for marked in [
        "#[cfg(any(test, feature = \"slow\"))]\npub fn one() {}\n",
        "#[tokio::test]\nasync fn one() {}\n",
        "#[cfg_attr(test, derive(Debug))]\npub struct One;\n",
        "#![cfg(test)]\n",
    ] {
        assert_eq!(
            app("src/lib.rs", marked),
            ["crates/app/src/lib.rs:1: tests beside the code: test through public functions, in the crate's tests/"]
        );
    }
    for unmarked in [
        "#[must_use = \"test\"]\npub fn one() -> u8 {\n    1\n}\n",
        "#[derive(Debug)]\npub struct Testing;\n",
        "pub fn test() {}\n",
    ] {
        assert_eq!(app("src/lib.rs", unmarked), Vec::<String>::new());
    }
}

#[test]
fn a_dependency_for_one_platform_is_held_to_the_row() {
    for section in ["dependencies", "dev-dependencies", "build-dependencies"] {
        let platform = format!("[target.'cfg(windows)'.{section}]\nhypha-app = {{ workspace = true }}\n");
        assert_eq!(
            stored(manifest("hypha-store", &platform)),
            [
                "crates/store/Cargo.toml:1: hypha-store depends on hypha-app, which its row in \
                 [workspace.metadata.layers] does not name: use what the row names, or ask the maintainer to \
                 extend the row"
            ]
        );
    }
}

#[test]
fn a_disk_call_named_as_a_path_touches_the_disk() {
    for named in [
        "places.iter().map(PathBuf::as_path).any(std::path::Path::exists)",
        "Path::is_file(&place)",
        "places.iter().filter_map(|place| place.to_str()).map(Path::new).any(Path::try_exists)",
    ] {
        let text = format!("pub fn there() -> bool {{\n    {named}\n}}\n");
        let found = app("src/lib.rs", &text);
        assert_eq!(found.len(), 1, "{found:?}");
        assert!(
            found
                .first()
                .is_some_and(|one| one.starts_with("crates/app/src/lib.rs:2: .") && one.contains(" touches the disk")),
            "{found:?}"
        );
    }
    for unnamed in ["Path::exists_soon(&place)", "place.existsx()", "exists(place)"] {
        let text = format!("pub fn there() -> bool {{\n    {unnamed}\n}}\n");
        assert_eq!(app("src/lib.rs", &text), Vec::<String>::new());
    }
}

#[test]
fn tokio_reads_a_clock_only_where_std_may() {
    let text = "pub fn started() -> tokio::time::Instant {\n    tokio::time::Instant::now()\n}\n";
    let expected = [1, 2].map(|line| {
        [
            format!(
                "crates/app/src/lib.rs:{line}: Instant reads a clock, which only crates/hypha/ may do: \
                 take the value as a parameter"
            ),
            format!(
                "crates/app/src/lib.rs:{line}: tokio::time waits on a timer, which only crates/hypha/, \
                 crates/mcp/, crates/web/ may do: take the value as a parameter"
            ),
        ]
    });
    assert_eq!(app("src/lib.rs", text), expected.concat());
}

#[test]
fn only_the_web_view_opens_the_network_and_it_waits_on_timers_but_reads_no_clock() {
    let text = "use std::net::TcpStream;\nuse tokio::net::TcpListener;\nuse tokio::time::timeout;\n";
    let source = |path: &str| Source {
        path: path.to_owned(),
        text: text.to_owned(),
    };
    assert_eq!(
        reaches(&source("crates/web/src/serve.rs"), &scan(text).code),
        Vec::new()
    );
    let found: Vec<String> = reaches(&source("crates/mcp/src/lib.rs"), &scan(text).code)
        .iter()
        .map(ToString::to_string)
        .collect();
    let expected = ["std::net", "tokio::net"].iter().zip(1..).map(|(used, line)| {
        format!(
            "crates/mcp/src/lib.rs:{line}: {used} opens the network, which only crates/web/ may do: \
             take the value as a parameter"
        )
    });
    assert_eq!(found, expected.collect::<Vec<String>>());
    let reading = "pub fn started() -> tokio::time::Instant {\n    tokio::time::Instant::now()\n}\n";
    let web = Source {
        path: "crates/web/src/serve.rs".to_owned(),
        text: reading.to_owned(),
    };
    assert_eq!(reaches(&web, &scan(reading).code).len(), 2);
}

#[test]
fn mcp_waits_on_a_timer_but_reads_no_clock() {
    let source = |text: &str| Source {
        path: "crates/mcp/src/lib.rs".to_owned(),
        text: text.to_owned(),
    };
    let waiting =
        "pub async fn beat() {\n    tokio::time::interval(core::time::Duration::from_secs(300)).tick().await;\n}\n";
    assert_eq!(reaches(&source(waiting), &scan(waiting).code), Vec::new());
    let reading = "pub fn started() -> tokio::time::Instant {\n    tokio::time::Instant::now()\n}\n";
    let found: Vec<String> = reaches(&source(reading), &scan(reading).code)
        .iter()
        .map(ToString::to_string)
        .collect();
    assert_eq!(
        found,
        [1, 2].map(|line| {
            format!(
                "crates/mcp/src/lib.rs:{line}: Instant reads a clock, which only crates/hypha/ may do: \
                 take the value as a parameter"
            )
        })
    );
}

#[test]
fn a_random_value_comes_in_as_a_parameter() {
    let text = "use std::hash::BuildHasher;\npub fn drawn() -> u64 {\n    \
                std::collections::hash_map::RandomState::new().hash_one(0_u8)\n}\n";
    let expected = [
        "crates/store/src/lib.rs:3: RandomState draws a random value, which only crates/hypha/ may do: \
         take the value as a parameter",
    ];
    assert_eq!(store("src/lib.rs", text), expected);
    assert_eq!(store("src/lib.rs", "pub struct RandomStates;\n"), Vec::<String>::new());
}

#[test]
fn a_build_script_an_example_or_a_bench_is_refused() {
    let mut workspace = sound(&[], &[]);
    for member in &mut workspace.members {
        member.unread = ["build.rs", "examples", "benches"]
            .map(|unread| format!("{}/{unread}", member.folder))
            .into();
    }
    let problem = "cargo builds it, but the gate holds only src/ and tests/ to its rules: move the code there, \
                   or ask the maintainer";
    let expected: Vec<String> = ["crates/app", "crates/store"]
        .iter()
        .flat_map(|folder| ["benches", "build.rs", "examples"].map(|unread| format!("{folder}/{unread}:1: {problem}")))
        .collect();
    assert_eq!(problems(&workspace), expected);
}

#[test]
fn a_target_points_cargo_at_no_file_of_its_own_choice() {
    let pointing = [
        ("[lib]\npath = \"lib/lib.rs\"\n", "[lib] path = \"lib/lib.rs\""),
        (
            "[[bin]]\nname = \"tool\"\npath = \"tools/tool.rs\"\n",
            "[bin] path = \"tools/tool.rs\"",
        ),
        (
            "[[test]]\nname = \"one\"\npath = \"checks/one.rs\"\n",
            "[test] path = \"checks/one.rs\"",
        ),
        (
            "[[example]]\nname = \"one\"\npath = \"one.rs\"\n",
            "[example] path = \"one.rs\"",
        ),
        (
            "[[bench]]\nname = \"one\"\npath = \"one.rs\"\n",
            "[bench] path = \"one.rs\"",
        ),
        ("build = \"generate.rs\"\n", "package.build = \"generate.rs\""),
    ];
    for (target, key) in pointing {
        let pointed = manifest("hypha-store", "").replace("[lints]", &format!("{target}\n[lints]"));
        assert_eq!(
            stored(pointed),
            [format!(
                "crates/store/Cargo.toml:1: {key} points cargo at a file the gate does not read: keep the file \
                 where cargo finds it by itself, and drop the key"
            )]
        );
    }
    let kept = "[lib]\nname = \"store\"\n\n[[bin]]\nname = \"store\"\n";
    assert_eq!(stored(manifest("hypha-store", kept)), Vec::<String>::new());
    let unbuilt = manifest("hypha-store", "").replace("[lints]", "build = false\n\n[lints]");
    assert_eq!(stored(unbuilt), Vec::<String>::new());
}
