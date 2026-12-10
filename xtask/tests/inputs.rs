use std::error::Error;
use std::fs;
use std::path::{Path, PathBuf};

use hypha_testkit::fresh;
use serde_json::json;
use xtask::files::TRACKED;
use xtask::gate::{Machine, run};
use xtask::inputs::{BUILD, CASED, LEFT_NO_LIST, READ_UNTRACKED, WRITE_AS_TRACKED};

fn listing(paths: &[&str]) -> Vec<u8> {
    paths.iter().flat_map(|path| path.bytes().chain([0])).collect()
}

fn session(root: &Path, built: Option<&str>, tracked: &[&str]) -> (bool, Vec<String>) {
    let mut told = Vec::new();
    let passed = run(
        &["inputs".to_owned()],
        root,
        &Machine::default(),
        &mut |_, _| true,
        &mut |step, _| {
            if *step == BUILD {
                built.map(|text| text.as_bytes().to_vec())
            } else if *step == TRACKED {
                Some(listing(tracked))
            } else {
                None
            }
        },
        &mut |line| told.push(line.to_owned()),
    );
    let found = told.into_iter().filter(|line| !line.starts_with("xtask: ")).collect();
    (passed, found)
}

fn artifact(package: &str, built: &Path) -> String {
    json!({ "reason": "compiler-artifact", "package_id": package, "filenames": [built] }).to_string()
}

fn unit(out: &Path, name: &str, read: &[&str]) -> Result<PathBuf, Box<dyn Error>> {
    let rules = read.join(":\n") + ":\n";
    let list = out.join(format!("{name}.d"));
    fs::write(
        &list,
        format!(
            "{}: {}\n\n{rules}# env-dep:CARGO_PKG_DESCRIPTION=Tools:\n",
            list.display(),
            read.join(" ")
        ),
    )?;
    Ok(out.join(format!("lib{name}.rmeta")))
}

const MEMBER: &str = "path+file:///work/crates/one#one@1.0.0";

#[test]
fn a_file_the_build_reads_and_git_does_not_track_is_named_once() -> Result<(), Box<dyn Error>> {
    let root = fresh!("inputs-read")?;
    let elsewhere = fresh!("inputs-elsewhere")?.join("lib.rs");
    let out = root.join("target").join("out");
    fs::create_dir_all(&out)?;
    let outside = elsewhere.display().to_string();
    let library = unit(
        &out,
        "one-abc",
        &[
            "crates/one/src/lib.rs",
            "crates/one/src/../page/index.html",
            "crates/one/src/a\\ b.txt",
            &outside,
        ],
    )?;
    let tests = unit(
        &out,
        "one-def",
        &["crates/one/src/lib.rs", "crates/one/src/../page/index.html"],
    )?;
    let report = [
        artifact(MEMBER, &library),
        artifact(MEMBER, &tests),
        artifact(
            "registry+https://github.com/rust-lang/crates.io-index#serde@1.0.0",
            &out.join("libserde-x.rmeta"),
        ),
        json!({ "reason": "build-finished", "success": true }).to_string(),
        String::new(),
    ]
    .join("\n");
    let (passed, found) = session(
        &root,
        Some(&report),
        &["crates/one/src/lib.rs", "crates/one/src/a b.txt"],
    );
    assert!(!passed);
    assert_eq!(found, [format!("crates/one/page/index.html:1: {READ_UNTRACKED}")]);
    Ok(())
}

#[test]
fn a_file_named_by_its_absolute_path_is_found_under_a_root_written_with_dots() -> Result<(), Box<dyn Error>> {
    let root = fresh!("inputs-absolute")?;
    let out = root.join("target").join("out");
    fs::create_dir_all(out.join("tool"))?;
    let embedded = root.join("crates").join("one").join("page").join("index.html");
    let library = unit(&out, "one-abc", &[&embedded.display().to_string()])?;
    let written = out.join("tool").join("..").join("..").join("..");
    let (passed, found) = session(&written, Some(&artifact(MEMBER, &library)), &[]);
    assert!(!passed);
    assert_eq!(found, [format!("crates/one/page/index.html:1: {READ_UNTRACKED}")]);
    Ok(())
}

#[test]
fn a_build_that_reads_only_tracked_files_passes() -> Result<(), Box<dyn Error>> {
    let root = fresh!("inputs-clean")?;
    let out = root.join("target").join("out");
    fs::create_dir_all(&out)?;
    let library = unit(
        &out,
        "one-abc",
        &["crates/one/src/lib.rs", "./crates/one/src/../src/lib.rs"],
    )?;
    let (passed, found) = session(&root, Some(&artifact(MEMBER, &library)), &["crates/one/src/lib.rs"]);
    assert_eq!((passed, found), (true, Vec::new()));
    Ok(())
}

#[test]
fn a_unit_that_left_no_list_of_what_it_read_is_named() -> Result<(), Box<dyn Error>> {
    let root = fresh!("inputs-unlisted")?;
    let missing = root.join("target").join("libone-abc.rmeta");
    let (passed, found) = session(&root, Some(&artifact(MEMBER, &missing)), &[]);
    assert!(!passed);
    let list = root.join("target").join("one-abc.d");
    assert_eq!(found, [format!("{}:1: {LEFT_NO_LIST}", list.display())]);
    Ok(())
}

#[test]
fn the_session_fails_and_says_why_when_the_build_or_git_fails() -> Result<(), Box<dyn Error>> {
    let root = fresh!("inputs-failed")?;
    let (passed, found) = session(&root, None, &[]);
    assert!(!passed);
    assert_eq!(found.len(), 1, "{found:?}");
    assert!(
        found
            .first()
            .is_some_and(|line| line.starts_with("cargo clippy cannot build ")),
        "{found:?}"
    );
    Ok(())
}

#[test]
fn a_file_read_by_a_name_that_git_tracks_in_other_case_says_how_git_writes_it() -> Result<(), Box<dyn Error>> {
    let root = fresh!("inputs-case")?;
    let out = root.join("target").join("out");
    fs::create_dir_all(&out)?;
    let library = unit(&out, "one-abc", &["crates/one/src/ZCASE.txt"])?;
    let (passed, found) = session(
        &root,
        Some(&artifact(MEMBER, &library)),
        &["crates/one/src/Ycase.txt", "crates/one/src/Zcase.txt"],
    );
    assert!(!passed);
    assert_eq!(
        found,
        [format!(
            "crates/one/src/ZCASE.txt:1: {CASED} crates/one/src/Zcase.txt{WRITE_AS_TRACKED}"
        )]
    );
    Ok(())
}
