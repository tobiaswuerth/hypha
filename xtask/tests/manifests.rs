mod common;

use common::{manifest, member, sound};
use xtask::shape::violations;
use xtask::workspace::Workspace;

fn store(manifest: String) -> Workspace {
    let mut workspace = sound(&[], &[]);
    workspace.members[1] = member("crates/store", manifest, &[]);
    workspace
}

fn problems(workspace: &Workspace) -> Vec<String> {
    violations(workspace).iter().map(ToString::to_string).collect()
}

fn problem(workspace: &Workspace) -> String {
    let found = problems(workspace);
    assert_eq!(found.len(), 1, "{found:?}");
    found.concat()
}

#[test]
fn a_sound_workspace_has_no_violation() {
    assert_eq!(problems(&sound(&[], &[])), Vec::<String>::new());
}

#[test]
fn a_root_manifest_that_is_no_toml_is_named() {
    let workspace = Workspace {
        manifest: "[workspace".to_owned(),
        ..sound(&[], &[])
    };
    assert!(problem(&workspace).starts_with("Cargo.toml:1: is no TOML: "));
}

#[test]
fn a_folder_of_crates_that_is_no_member_is_named_and_so_is_a_member_without_a_folder() {
    let mut workspace = sound(&[], &[]);
    workspace.members[0] = member("crates/stray", manifest("hypha-app", ""), &[]);
    let found = problems(&workspace);
    assert_eq!(found.len(), 2, "{found:?}");
    assert!(found[0].starts_with("Cargo.toml:1: crates/app is a member or a folder, not both: "));
    assert!(found[1].starts_with("Cargo.toml:1: crates/stray is a member or a folder, not both: "));
}

#[test]
fn a_members_manifest_that_is_no_toml_is_named() {
    assert_eq!(
        problem(&store("[package".to_owned())),
        "crates/store/Cargo.toml:1: is no TOML"
    );
}

#[test]
fn a_crate_without_a_row_is_told_to_add_one() {
    let found = problem(&store(manifest("hypha-other", "")));
    assert!(found.starts_with("crates/store/Cargo.toml:1: hypha-other has no row in [workspace.metadata.layers]"));
}

#[test]
fn a_field_the_workspace_sets_is_taken_from_it() {
    for own in ["edition = \"2021\"", ""] {
        let found = problem(&store(
            manifest("hypha-store", "").replace("edition.workspace = true", own),
        ));
        assert!(found.starts_with("crates/store/Cargo.toml:1: does not take edition from the workspace: "));
    }
}

#[test]
fn a_crate_takes_the_workspaces_lints() {
    let own = manifest("hypha-store", "").replace("[lints]\nworkspace = true", "");
    assert!(
        problem(&store(own)).starts_with("crates/store/Cargo.toml:1: does not take its lints from the workspace: ")
    );
}

#[test]
fn a_dependency_outside_the_row_is_named_in_every_section() {
    for section in ["dependencies", "dev-dependencies", "build-dependencies"] {
        let found = problem(&store(manifest(
            "hypha-store",
            &format!("[{section}]\nhypha-app = {{ workspace = true }}\n"),
        )));
        assert!(found.starts_with("crates/store/Cargo.toml:1: hypha-store depends on hypha-app, which its row"));
    }
}

#[test]
fn a_dependency_is_specified_by_the_workspace_alone() {
    let found = problem(&store(manifest(
        "hypha-store",
        "[dependencies]\nrusqlite = \"0.43.0\"\n",
    )));
    assert!(found.starts_with("crates/store/Cargo.toml:1: specifies rusqlite itself: "));
}

#[test]
fn the_testkit_is_for_tests_alone() {
    let mut workspace = sound(&[], &[]);
    let shipping = "[dependencies]\nhypha-store = { workspace = true }\nhypha-testkit = { workspace = true }\n";
    workspace.members[0] = member("crates/app", manifest("hypha-app", shipping), &[]);
    assert!(
        problem(&workspace).starts_with("crates/app/Cargo.toml:1: ships hypha-testkit, which is for tests alone: ")
    );
    let testing = "[dev-dependencies]\nhypha-testkit = { workspace = true }\n";
    workspace.members[0] = member("crates/app", manifest("hypha-app", testing), &[]);
    assert_eq!(problems(&workspace), Vec::<String>::new());
}
