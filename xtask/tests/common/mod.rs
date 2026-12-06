use xtask::pinned::{ALIAS, LINKS, LINTS};
use xtask::shape::violations;
use xtask::workspace::{Member, Source, Workspace};

const MEMBERS: &str = "[workspace]\nmembers = [\"crates/app\", \"crates/store\"]\n";
const RELEASE: &str = "[profile.release]\noverflow-checks = true\n";
const LAYERS: &str =
    "[workspace.metadata.layers]\nhypha-app = [\"hypha-store\", \"hypha-testkit\"]\nhypha-store = [\"rusqlite\"]\n";

pub fn manifest(name: &str, dependencies: &str) -> String {
    format!(
        "[package]\nname = \"{name}\"\nversion.workspace = true\nedition.workspace = true\n\
         rust-version.workspace = true\npublish.workspace = true\n\n[lints]\nworkspace = true\n\n{dependencies}"
    )
}

pub fn member(folder: &str, manifest: String, sources: &[(&str, &str)]) -> Member {
    let sources = sources.iter().map(|(path, text)| Source {
        path: format!("{folder}/{path}"),
        text: (*text).to_owned(),
    });
    Member {
        folder: folder.to_owned(),
        manifest,
        sources: sources.collect(),
        unread: Vec::new(),
    }
}

pub fn sound(app: &[(&str, &str)], store: &[(&str, &str)]) -> Workspace {
    let app = member(
        "crates/app",
        manifest("hypha-app", "[dependencies]\nhypha-store = { workspace = true }\n"),
        app,
    );
    let store = member(
        "crates/store",
        manifest("hypha-store", "[dependencies]\nrusqlite = { workspace = true }\n"),
        store,
    );
    Workspace {
        manifest: format!("{MEMBERS}\n{LINTS}\n{RELEASE}\n{LAYERS}"),
        config: format!("{LINKS}[alias]\nxtask = \"{ALIAS}\"\n"),
        clippy_files: Vec::new(),
        cargo_files: Vec::new(),
        members: vec![app, store],
        pages: Vec::new(),
    }
}

pub fn problems(workspace: &Workspace) -> Vec<String> {
    violations(workspace).iter().map(ToString::to_string).collect()
}
