use std::error::Error;
use std::fs;
use std::path::Path;

use hypha_testkit::fresh;
use xtask::shape::violations;
use xtask::workspace::{Member, Source, Workspace, read};

#[test]
fn a_workspace_is_read_with_every_source_of_every_member_in_order() -> Result<(), Box<dyn Error>> {
    let root = fresh!("reading")?;
    for folder in [
        "crates/one/src/deep",
        "crates/one/tests",
        "crates/one/benches",
        "xtask/src",
        "xtask/examples",
    ] {
        fs::create_dir_all(root.join(folder))?;
    }
    let files = [
        ("Cargo.toml", "root"),
        ("crates/one/Cargo.toml", "one"),
        ("crates/one/src/lib.rs", "lib"),
        ("crates/one/src/deep/part.rs", "part"),
        ("crates/one/src/notes.txt", "notes"),
        ("crates/one/tests/one.rs", "test"),
        ("crates/one/build.rs", "build"),
        ("crates/one/benches/one.rs", "bench"),
        ("xtask/Cargo.toml", "tools"),
        ("xtask/src/main.rs", "main"),
    ];
    for (path, text) in files {
        fs::write(root.join(path), text)?;
    }
    let source = |path: &str, text: &str| Source {
        path: path.to_owned(),
        text: text.to_owned(),
    };
    let one = Member {
        folder: "crates/one".to_owned(),
        manifest: "one".to_owned(),
        sources: vec![
            source("crates/one/src/deep/part.rs", "part"),
            source("crates/one/src/lib.rs", "lib"),
            source("crates/one/tests/one.rs", "test"),
        ],
        unread: vec!["crates/one/build.rs".to_owned(), "crates/one/benches".to_owned()],
    };
    let tools = Member {
        folder: "xtask".to_owned(),
        manifest: "tools".to_owned(),
        sources: vec![source("xtask/src/main.rs", "main")],
        unread: vec!["xtask/examples".to_owned()],
    };
    assert_eq!(
        read(&root)?,
        Workspace {
            manifest: "root".to_owned(),
            config: String::new(),
            clippy_files: Vec::new(),
            cargo_files: Vec::new(),
            members: vec![one, tools],
            pages: Vec::new(),
        }
    );
    Ok(())
}

#[test]
fn every_file_of_the_page_written_by_hand_is_read_in_order_and_its_json_is_not() -> Result<(), Box<dyn Error>> {
    let root = fresh!("page")?;
    for folder in ["crates/web/page/tests", "xtask"] {
        fs::create_dir_all(root.join(folder))?;
    }
    let files = [
        ("Cargo.toml", "root"),
        ("crates/web/Cargo.toml", "web"),
        ("xtask/Cargo.toml", "tools"),
        ("crates/web/page/index.html", "html"),
        ("crates/web/page/app.js", "js"),
        ("crates/web/page/board.css", "css"),
        ("crates/web/page/types.d.ts", "ts"),
        ("crates/web/page/icon.svg", "svg"),
        ("crates/web/page/README", "none"),
        ("crates/web/page/tests/fake.js", "test"),
        ("crates/web/page/tests/fixture.json", "{}"),
    ];
    for (path, text) in files {
        fs::write(root.join(path), text)?;
    }
    let paths: Vec<String> = read(&root)?.pages.into_iter().map(|page| page.path).collect();
    assert_eq!(
        paths,
        [
            "crates/web/page/app.js",
            "crates/web/page/board.css",
            "crates/web/page/icon.svg",
            "crates/web/page/index.html",
            "crates/web/page/tests/fake.js",
            "crates/web/page/types.d.ts",
        ]
    );
    Ok(())
}

#[test]
fn the_configuration_is_read_and_no_file_of_crates_is_a_member() -> Result<(), Box<dyn Error>> {
    let root = fresh!("configured")?;
    for folder in [".cargo", "crates/one/.cargo", "xtask/.cargo"] {
        fs::create_dir_all(root.join(folder))?;
    }
    let files = [
        ("Cargo.toml", "root"),
        (".cargo/config.toml", "config"),
        ("clippy.toml", ""),
        ("crates/.clippy.toml", ""),
        ("crates/one/Cargo.toml", "one"),
        ("crates/one/clippy.toml", ""),
        (".cargo/config", ""),
        ("xtask/.cargo/config.toml", ""),
        ("crates/one/.cargo/config", ""),
        ("xtask/Cargo.toml", "tools"),
        ("xtask/.clippy.toml", ""),
    ];
    for (path, text) in files {
        fs::write(root.join(path), text)?;
    }
    let workspace = read(&root)?;
    let folders: Vec<&str> = workspace.members.iter().map(|member| member.folder.as_str()).collect();
    assert_eq!(folders, ["crates/one", "xtask"]);
    assert_eq!(workspace.config, "config");
    assert_eq!(
        workspace.clippy_files,
        [
            "clippy.toml",
            "crates/.clippy.toml",
            "crates/one/clippy.toml",
            "xtask/.clippy.toml"
        ]
    );
    assert_eq!(
        workspace.cargo_files,
        [".cargo/config", "crates/one/.cargo/config", "xtask/.cargo/config.toml"]
    );
    Ok(())
}

#[test]
fn a_folder_that_is_no_workspace_is_not_read() -> Result<(), Box<dyn Error>> {
    assert!(read(&fresh!("unreadable")?).is_err());
    Ok(())
}

#[test]
fn a_source_that_cannot_be_read_fails_the_reading() -> Result<(), Box<dyn Error>> {
    let root = fresh!("folder-named-as-a-source")?;
    fs::create_dir_all(root.join("crates/one/src/deep/folder.rs"))?;
    fs::write(root.join("Cargo.toml"), "root")?;
    fs::write(root.join("crates/one/Cargo.toml"), "one")?;
    assert!(read(&root).is_err());
    Ok(())
}

#[test]
fn this_workspace_has_no_violation() -> Result<(), Box<dyn Error>> {
    let found = violations(&read(&Path::new(env!("CARGO_MANIFEST_DIR")).join(".."))?);
    assert_eq!(found, Vec::new(), "{found:#?}");
    Ok(())
}
