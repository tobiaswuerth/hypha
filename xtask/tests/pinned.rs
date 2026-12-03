mod common;

use common::{problems, sound};
use xtask::pinned::{ALIAS, LINKS, LINTS, environment, steers};
use xtask::workspace::Workspace;

const DIFFERS: &str = "Cargo.toml:1: the lint table differs from the one the maintainer approved: undo the change, \
                       or ask the maintainer to change the table and xtask's copy together";
const UNLINKED: &str = ".cargo/config.toml:1: hypha.exe does not hold its C runtime, so it starts only on a Windows \
                        that has the Visual C++ runtime: write [target.x86_64-pc-windows-msvc] and under it rustflags \
                        = [\"-C\", \"target-feature=+crt-static\"]";

fn loosens(line: usize, word: &str) -> String {
    format!(
        ".cargo/config.toml:{line}: {word} can loosen the lint table for every build: remove it, or ask the maintainer"
    )
}

fn configured(config: &str) -> Vec<String> {
    let workspace = Workspace {
        config: config.to_owned(),
        ..sound(&[], &[])
    };
    problems(&workspace)
}

fn manifested(from: &str, to: &str) -> Vec<String> {
    let mut workspace = sound(&[], &[]);
    workspace.manifest = workspace.manifest.replace(from, to);
    assert_ne!(workspace.manifest, sound(&[], &[]).manifest);
    problems(&workspace)
}

#[test]
fn the_lint_table_is_the_one_the_maintainer_approved() {
    assert_eq!(manifested("panic = \"deny\"", "panic = \"warn\""), [DIFFERS]);
    assert_eq!(manifested("todo = \"deny\"\n", ""), [DIFFERS]);
    assert_eq!(
        manifested("todo = \"deny\"", "todo = \"deny\"\ntoo_many_lines = \"allow\""),
        [DIFFERS]
    );
    assert_eq!(manifested("priority = -1 }", "priority = 0 }"), [DIFFERS]);
    assert_eq!(manifested(LINTS, ""), [DIFFERS]);
    assert_eq!(
        manifested(LINTS, &format!("{LINTS}\n[workspace.lints.rustdoc]\nall = \"allow\"\n")),
        [DIFFERS]
    );
}

#[test]
fn the_release_build_checks_for_overflow_as_the_tested_build_does() {
    let expected = [
        "Cargo.toml:1: the release build wraps on overflow where the tested build panics: \
         set overflow-checks = true under [profile.release]",
    ];
    assert_eq!(manifested("overflow-checks = true", "opt-level = 3"), expected);
    assert_eq!(manifested("[profile.release]", "[profile.bench]"), expected);
}

#[test]
fn the_xtask_alias_builds_with_a_locked_cargo_lock() {
    let expected = [format!(
        ".cargo/config.toml:1: the xtask alias is not `{ALIAS}`, and without --locked cargo rewrites a stale \
         Cargo.lock before the gate checks it: write xtask = \"{ALIAS}\" under [alias]"
    )];
    assert_eq!(
        configured(&format!("{LINKS}[alias]\nxtask = \"run --quiet --package xtask --\"\n")),
        expected
    );
    assert_eq!(configured(LINKS), expected);
    let [alias] = expected;
    assert_eq!(configured("[alias\n"), [UNLINKED.to_owned(), alias]);
}

#[test]
fn the_windows_binary_holds_its_c_runtime() {
    let alias = format!("[alias]\nxtask = \"{ALIAS}\"\n");
    assert_eq!(configured(&format!("{alias}{LINKS}")), Vec::<String>::new());
    assert_eq!(configured(&alias), [UNLINKED]);
    let elsewhere = LINKS.replace("x86_64-pc-windows-msvc", "x86_64-unknown-linux-gnu");
    assert_ne!(elsewhere, LINKS);
    assert_eq!(
        configured(&format!("{alias}{elsewhere}")),
        [UNLINKED.to_owned(), loosens(4, "rustflags")]
    );
}

#[test]
fn only_the_approved_flags_link_the_windows_binary_and_only_where_they_are_approved() {
    let alias = format!("[alias]\nxtask = \"{ALIAS}\"\n");
    let more = LINKS.replace("\"]", "\", \"-Awarnings\"]");
    assert_ne!(more, LINKS);
    assert_eq!(
        configured(&format!("{alias}{more}")),
        [UNLINKED.to_owned(), loosens(4, "-Awarnings"), loosens(4, "rustflags")]
    );
    let flags = LINKS.lines().last().unwrap_or_default();
    assert_eq!(
        configured(&format!("{alias}{LINKS}\n[build]\n{flags}\n")),
        [loosens(7, "rustflags")]
    );
    let apart = LINKS.replace("]\nrustflags", "]\n\nrustflags");
    assert_ne!(apart, LINKS);
    assert_eq!(configured(&format!("{alias}{apart}")), [loosens(5, "rustflags")]);
}

#[test]
fn no_flag_in_the_cargo_configuration_loosens_the_lint_table() {
    let alias = format!("{LINKS}[alias]\nxtask = \"{ALIAS}\"\n");
    for (loosening, word) in [
        ("[build]\nrustflags = [\"-Dwarnings\"]", "rustflags"),
        ("build.rustflags = [\"-Dwarnings\"]", "rustflags"),
        ("[target.'cfg(windows)']\nrustflags = []", "rustflags"),
        ("[env]\nCARGO_BUILD_RUSTFLAGS = \"\"", "CARGO_BUILD_RUSTFLAGS"),
        ("[env]\nCLIPPY_CONF_DIR = \"target\"", "CLIPPY_CONF_DIR"),
        ("lax = \"clippy -- -Aclippy::all\"", "-Aclippy::all"),
        ("lax = [\"clippy\", \"--\", \"-A\", \"warnings\"]", "-A"),
        ("lax = \"clippy -- --allow warnings\"", "--allow"),
        ("lax = \"clippy -- --cap-lints=warn\"", "--cap-lints"),
    ] {
        let config = format!("{alias}{loosening}\n");
        assert_eq!(configured(&config), [loosens(config.lines().count(), word)]);
    }
    let strict = format!("{alias}check-all = \"clippy --all-targets --allow-dirty -- -Dwarnings\"\n");
    assert_eq!(configured(&strict), Vec::<String>::new());
}

#[test]
fn clippy_takes_no_configuration_beside_the_lint_table() {
    let workspace = Workspace {
        clippy_files: vec!["clippy.toml".to_owned(), "crates/app/.clippy.toml".to_owned()],
        ..sound(&[], &[])
    };
    let problem = "configures clippy beside the lint table: delete it, or ask the maintainer to change the table";
    assert_eq!(
        problems(&workspace),
        [
            format!("clippy.toml:1: {problem}"),
            format!("crates/app/.clippy.toml:1: {problem}")
        ]
    );
}

#[test]
fn no_profile_turns_overflow_checks_off() {
    let problem = |place: &str| {
        format!(
            "[{place}] turns overflow checks off, so that build wraps where the tested build panics: \
             set overflow-checks = true"
        )
    };
    assert_eq!(
        manifested("overflow-checks = true", "overflow-checks = false"),
        [format!("Cargo.toml:1: {}", problem("profile.release"))]
    );
    for (profile, place) in [
        ("[profile.dev]\noverflow-checks = false\n", "profile.dev"),
        ("[profile.test]\noverflow-checks = \"no\"\n", "profile.test"),
        (
            "[profile.release.package.\"*\"]\noverflow-checks = false\n",
            "profile.release.package.*",
        ),
        (
            "[profile.dev.build-override]\noverflow-checks = false\n",
            "profile.dev.build-override",
        ),
    ] {
        let mut workspace = sound(&[], &[]);
        workspace.manifest.push_str(profile);
        assert_eq!(problems(&workspace), [format!("Cargo.toml:1: {}", problem(place))]);
        let config = format!("{LINKS}[alias]\nxtask = \"{ALIAS}\"\n{profile}");
        assert_eq!(
            configured(&config),
            [format!(".cargo/config.toml:1: {}", problem(place))]
        );
    }
    let mut workspace = sound(&[], &[]);
    workspace
        .manifest
        .push_str("[profile.dev]\noverflow-checks = true\nopt-level = 1\n");
    assert_eq!(problems(&workspace), Vec::<String>::new());
}

#[test]
fn cargo_takes_no_configuration_beside_its_pinned_file() {
    let workspace = Workspace {
        cargo_files: vec![".cargo/config".to_owned(), "crates/app/.cargo/config.toml".to_owned()],
        ..sound(&[], &[])
    };
    let problem = "configures cargo beside .cargo/config.toml, out of the gate's sight: move what it holds there, \
                   and delete it";
    assert_eq!(
        problems(&workspace),
        [
            format!(".cargo/config:1: {problem}"),
            format!("crates/app/.cargo/config.toml:1: {problem}")
        ]
    );
}

#[test]
fn a_variable_that_steers_the_build_is_named_and_others_are_not() {
    let variables = [
        ("RUSTFLAGS", "--cap-lints=warn"),
        ("CARGO_ENCODED_RUSTFLAGS", "-Awarnings"),
        ("CARGO_TARGET_X86_64_PC_WINDOWS_MSVC_RUSTFLAGS", "-Awarnings"),
        ("Clippy_Conf_Dir", "target"),
        ("CARGO_ALIAS_XTASK", "run --package xtask --"),
        ("CARGO_PROFILE_RELEASE_OVERFLOW_CHECKS", "false"),
        ("RUSTFLAGS_UNUSED", " "),
        ("CARGO_INCREMENTAL", "0"),
        ("PATH", "/usr/bin"),
    ]
    .map(|(name, value)| (name.to_owned(), value.to_owned()));
    let named: Vec<String> = [
        "CARGO_ALIAS_XTASK",
        "CARGO_ENCODED_RUSTFLAGS",
        "CARGO_PROFILE_RELEASE_OVERFLOW_CHECKS",
        "CARGO_TARGET_X86_64_PC_WINDOWS_MSVC_RUSTFLAGS",
        "Clippy_Conf_Dir",
        "RUSTFLAGS",
    ]
    .map(|name| {
        format!(
            "{name} is set, and it can loosen the lint table or the tested build: unset it for the gate, or ask \
             the maintainer"
        )
    })
    .into();
    assert_eq!(environment(&variables), named);
    assert!(steers("rustflags") && !steers("RUST_LOG"));
}
