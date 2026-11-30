use xtask::workspace::{Member, Source, Workspace};

const ROOT: &str = r#"
[workspace]
members = ["crates/app", "crates/store"]

[workspace.metadata.layers]
hypha-app = ["hypha-store", "hypha-testkit"]
hypha-store = ["rusqlite"]
"#;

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
        manifest: ROOT.to_owned(),
        members: vec![app, store],
    }
}
