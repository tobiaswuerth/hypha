mod common;

use common::{manifest, member, problems, sound};

const UNDECLARED: &str = "no module declares it, so nothing compiles, lints or covers it";

fn app(sources: &[(&str, &str)]) -> Vec<String> {
    problems(&sound(sources, &[]))
}

fn orphan(path: &str, stem: &str, parent: &str) -> String {
    format!("crates/app/{path}:1: {UNDECLARED}: add mod {stem}; to crates/app/{parent}, or delete the file")
}

#[test]
fn every_declared_file_passes_at_every_depth() {
    let sources = [
        ("src/lib.rs", "pub mod one;\npub(crate) mod three;\n"),
        ("src/main.rs", "mod five;\n"),
        ("src/five.rs", ""),
        ("src/one.rs", "mod two;\n"),
        ("src/one/two.rs", ""),
        ("src/three/mod.rs", "pub mod four;\n"),
        ("src/three/four.rs", ""),
        ("tests/one.rs", "mod common;\n"),
        ("tests/common/mod.rs", "mod helpers;\nmod deep;\n"),
        ("tests/common/helpers.rs", ""),
        ("tests/common/deep.rs", "mod er;\n"),
        ("tests/common/deep/er/mod.rs", "mod est;\n"),
        ("tests/common/deep/er/est.rs", ""),
        ("tests/whole/main.rs", "mod part;\n"),
        ("tests/whole/part.rs", ""),
    ];
    assert_eq!(app(&sources), Vec::<String>::new());
}

#[test]
fn a_file_below_a_module_folder_of_the_tests_is_declared_by_its_parent() {
    let common = [("tests/one.rs", "mod common;\n"), ("tests/common/mod.rs", "")];
    assert_eq!(
        app(&[common.to_vec(), vec![("tests/common/extra.rs", "")]].concat()),
        [orphan("tests/common/extra.rs", "extra", "tests/common/mod.rs")]
    );
    assert_eq!(
        app(&[common.to_vec(), vec![("tests/common/deep/mod.rs", "")]].concat()),
        [orphan("tests/common/deep/mod.rs", "deep", "tests/common/mod.rs")]
    );
    assert_eq!(
        app(&[common.to_vec(), vec![("tests/common/deep/er.rs", "")]].concat()),
        [orphan("tests/common/deep/er.rs", "er", "tests/common/deep.rs")]
    );
}

#[test]
fn a_file_is_pasted_into_no_module() {
    assert_eq!(
        app(&[(
            "src/lib.rs",
            "include!(\"../tools/generated.rs\");\npub const TEXT: &str = include_str!(\"one\");\n"
        )]),
        [
            "crates/app/src/lib.rs:1: pastes a file into the code with include!, out of every check's sight: \
             make the file a module"
        ]
    );
}

#[test]
fn a_file_no_module_declares_is_named_with_the_parent_to_declare_it_in() {
    assert_eq!(
        app(&[("src/lib.rs", "pub mod one;\n"), ("src/one.rs", ""), ("src/ago.rs", "")]),
        [orphan("src/ago.rs", "ago", "src/lib.rs")]
    );
    assert_eq!(
        app(&[("src/main.rs", ""), ("src/ago.rs", "")]),
        [orphan("src/ago.rs", "ago", "src/main.rs")]
    );
    assert_eq!(
        app(&[("src/lib.rs", ""), ("src/render/mod.rs", "")]),
        [orphan("src/render/mod.rs", "render", "src/lib.rs")]
    );
}

#[test]
fn a_nested_file_is_declared_by_its_folders_module() {
    let declared = [("src/lib.rs", "mod render;\n")];
    for (parent, expected) in [
        ("src/render.rs", "src/render.rs"),
        ("src/render/mod.rs", "src/render/mod.rs"),
    ] {
        let sources = [declared.to_vec(), vec![(parent, ""), ("src/render/line.rs", "")]].concat();
        assert_eq!(app(&sources), [orphan("src/render/line.rs", "line", expected)]);
    }
    assert_eq!(
        app(&[("src/lib.rs", ""), ("src/render/line.rs", "")]),
        [orphan("src/render/line.rs", "line", "src/render.rs")]
    );
}

#[test]
fn a_module_folder_of_the_tests_is_declared_by_a_test() {
    assert_eq!(
        app(&[("tests/one.rs", ""), ("tests/common/mod.rs", "")]),
        [orphan("tests/common/mod.rs", "common", "tests/one.rs")]
    );
    assert_eq!(
        app(&[("tests/common/mod.rs", "")]),
        [format!(
            "crates/app/tests/common/mod.rs:1: {UNDECLARED}: add mod common; to crates/app/tests/, or delete the file"
        )]
    );
}

#[test]
fn a_declaration_in_a_string_or_with_a_body_declares_no_file() {
    for parent in ["pub const NAME: &str = \"mod ago;\";\n", "mod ago {}\n"] {
        assert_eq!(
            app(&[("src/lib.rs", parent), ("src/ago.rs", "")]),
            [orphan("src/ago.rs", "ago", "src/lib.rs")]
        );
    }
}

#[test]
fn a_module_names_no_file_of_its_own_choice() {
    let pathed = "#[path = \"elsewhere.rs\"]\nmod ago;\n";
    let expected = |path: &str| {
        format!(
            "crates/app/{path}:1: points a module at its file with #[path]: name the file after its module, \
             and drop the attribute"
        )
    };
    assert_eq!(
        app(&[("src/lib.rs", pathed), ("src/ago.rs", "")]),
        [expected("src/lib.rs")]
    );
    assert_eq!(app(&[("tests/one.rs", pathed)]), [expected("tests/one.rs")]);
}

#[test]
fn every_member_is_held_to_its_own_files() {
    let mut workspace = sound(&[("src/lib.rs", "pub mod one;\n")], &[]);
    workspace.members.retain(|member| member.folder != "crates/store");
    workspace.members.push(member(
        "crates/store",
        manifest("hypha-store", ""),
        &[("src/lib.rs", ""), ("src/one.rs", "")],
    ));
    assert_eq!(
        problems(&workspace),
        [format!(
            "crates/store/src/one.rs:1: {UNDECLARED}: add mod one; to crates/store/src/lib.rs, or delete the file"
        )]
    );
}
