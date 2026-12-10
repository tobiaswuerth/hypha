use std::error::Error;
use std::fs;
use std::path::Path;
use std::process::Command;

use hypha_testkit::fresh;
use xtask::files::{IGNORED, MOST_BYTES, TRACKED, UNTRACKED, fold, forms};
use xtask::gate::{Machine, Step, capture, run};

const ADA: &str = r"C:\Users\Ada";
const FAILED: &str = "xtask: files failed. Change the files as each finding says. No finding is silenced.";
const HOMED: &str = "names this machine's home folder: write a path relative to the project";
const HIDDEN: &str = "git ignores it, though the build reads it, so a clean checkout builds without it: git add it and \
                      drop the rule that ignores it, or delete it";

fn listing(paths: &[&str]) -> Vec<u8> {
    paths.iter().flat_map(|path| path.bytes().chain([0])).collect()
}

fn session(root: &Path, home: &str, capture: &mut dyn FnMut(&Step, &Path) -> Option<Vec<u8>>) -> (bool, Vec<String>) {
    let mut told = Vec::new();
    let machine = Machine {
        home: home.to_owned(),
        variables: Vec::new(),
    };
    let passed = run(
        &["files".to_owned()],
        root,
        &machine,
        &mut |_, _| true,
        capture,
        &mut |line| told.push(line.to_owned()),
    );
    (passed, told)
}

fn found(root: &Path, home: &str, untracked: &[&str], tracked: &[&str]) -> Vec<String> {
    listed(root, home, &[(UNTRACKED, untracked), (TRACKED, tracked)])
}

fn listed(root: &Path, home: &str, listings: &[(Step, &[&str])]) -> Vec<String> {
    let (passed, told) = session(root, home, &mut |step, _| {
        let paths = listings.iter().find(|(listed, _)| listed == step);
        Some(paths.map_or_else(Vec::new, |(_, paths)| listing(paths)))
    });
    let found: Vec<String> = told.into_iter().filter(|line| !line.starts_with("xtask: ")).collect();
    assert_eq!(passed, found.is_empty());
    found
}

fn written(name: &str, files: &[(&str, &[u8])]) -> Result<Vec<String>, Box<dyn Error>> {
    let root = fresh!(name)?;
    for (path, bytes) in files {
        fs::write(root.join(path), bytes)?;
    }
    let tracked: Vec<&str> = files.iter().map(|(path, _)| *path).collect();
    Ok(found(&root, ADA, &[], &tracked))
}

fn git(folder: &Path, arguments: &[&str]) -> Result<(), Box<dyn Error>> {
    let output = Command::new("git").args(arguments).current_dir(folder).output()?;
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    Ok(())
}

#[test]
fn clean_text_binary_files_empty_files_and_deleted_files_pass() -> Result<(), Box<dyn Error>> {
    let root = fresh!("clean")?;
    fs::write(root.join("one.txt"), "one\n")?;
    fs::write(root.join("empty.txt"), "")?;
    fs::write(root.join("image.png"), [0x89, 0, 1])?;
    let tracked = ["one.txt", "empty.txt", "image.png", "deleted.txt"];
    assert_eq!(found(&root, ADA, &[], &tracked), Vec::<String>::new());
    Ok(())
}

#[test]
fn a_file_git_neither_tracks_nor_ignores_is_named_with_both_fixes() -> Result<(), Box<dyn Error>> {
    assert_eq!(
        found(&fresh!("untracked")?, ADA, &["crates/one/src/new.rs"], &[]),
        [
            "crates/one/src/new.rs:1: git neither tracks nor ignores it: git add -N crates/one/src/new.rs, \
             or name it in .gitignore"
        ]
    );
    Ok(())
}

#[test]
fn a_byte_order_mark_is_named() -> Result<(), Box<dyn Error>> {
    assert_eq!(
        written("marked", &[("marked.md", "\u{feff}# One\n".as_bytes())])?,
        ["marked.md:1: starts with a byte order mark: save it as UTF-8 without one"]
    );
    Ok(())
}

#[test]
fn text_read_in_another_encoding_and_saved_again_is_named_on_its_line() -> Result<(), Box<dyn Error>> {
    let garbled = "fine · × é – ’\nhypha \u{c2}\u{b7} shop\nclose \u{c3}\u{2014}\nit\u{e2}\u{20ac}\u{2122}s\n\
                   S\u{e3}o Paulo, \u{c3}ngel, \u{c2} tone, p\u{e2}t\u{e9}\n";
    let problem = "holds UTF-8 that was read in another encoding and saved again, like \u{c2}\u{b7} for \u{b7}: \
                   restore the characters, and edit with a tool that reads and writes UTF-8";
    assert_eq!(
        written("garbled", &[("page.js", garbled.as_bytes())])?,
        [2, 3, 4].map(|line| format!("page.js:{line}: {problem}"))
    );
    Ok(())
}

#[test]
fn a_merge_conflict_marker_is_named_on_its_line() -> Result<(), Box<dyn Error>> {
    let conflicted = "one\n<<<<<<< HEAD\ntwo\n=======\nthree\n>>>>>>> branch\n========\n<<<<<<<\n= ======= =\n";
    let problem = "holds a merge conflict marker: resolve the conflict and remove the markers";
    assert_eq!(
        written("conflicted", &[("CHANGELOG.md", conflicted.as_bytes())])?,
        [2, 4, 6].map(|line| format!("CHANGELOG.md:{line}: {problem}"))
    );
    Ok(())
}

#[test]
fn a_file_ends_with_a_newline() -> Result<(), Box<dyn Error>> {
    assert_eq!(
        written("open", &[("open.md", b"one\ntwo"), ("closed.md", b"one\r\ntwo\r\n")])?,
        ["open.md:2: does not end with a newline: end its last line with one"]
    );
    Ok(())
}

#[test]
fn a_file_is_no_larger_than_the_most_bytes_but_cargo_lock() -> Result<(), Box<dyn Error>> {
    let most = format!("{}\n", "x".repeat(MOST_BYTES - 1));
    let more = format!("{most}\n");
    let binary = [vec![0_u8], more.clone().into_bytes()].concat();
    let found = written(
        "large",
        &[
            ("most.txt", most.as_bytes()),
            ("more.txt", more.as_bytes()),
            ("more.bin", &binary),
            ("Cargo.lock", more.as_bytes()),
        ],
    )?;
    let problem = |size: usize| {
        format!("has {size} bytes, more than 524288: keep generated and large files out of git, or split it")
    };
    assert_eq!(
        found,
        [
            format!("more.bin:1: {}", problem(MOST_BYTES + 2)),
            format!("more.txt:1: {}", problem(MOST_BYTES + 1)),
        ]
    );
    Ok(())
}

#[test]
fn the_home_folder_of_this_machine_is_named_in_every_form_and_case() -> Result<(), Box<dyn Error>> {
    let text = "C:\\Users\\Ada\\notes\nc:/users/ada/notes\n/c/USERS/ADA/notes\nC:\\Users\\Bob\\notes\nUsers\\Ada\n";
    assert_eq!(
        written("homed", &[("README.md", text.as_bytes())])?,
        [1, 2, 3].map(|line| format!("README.md:{line}: {HOMED}"))
    );
    let root = fresh!("unhomed")?;
    fs::write(root.join("README.md"), text)?;
    assert_eq!(found(&root, "", &[], &["README.md"]), Vec::<String>::new());
    assert_eq!(found(&root, "/home/ada", &[], &["README.md"]), Vec::<String>::new());
    Ok(())
}

#[test]
fn a_home_folder_is_known_in_every_form_a_path_takes() {
    let windows = ["c:/users/ada", "/c/users/ada"];
    assert_eq!(forms(ADA), windows);
    assert_eq!(forms("C:/Users/Ada/"), windows);
    assert_eq!(forms(r"C:\\Users\\Ada"), windows);
    assert_eq!(forms("/c/Users/Ada"), windows);
    assert_eq!(forms("/home/Ada"), ["/home/ada"]);
    assert_eq!(forms("/9/ada"), ["/9/ada"]);
    assert_eq!(forms(""), Vec::<String>::new());
    assert_eq!(forms("/"), Vec::<String>::new());
    assert_eq!(
        forms(r"C:\Users\Ada Lovelace"),
        [
            "c:/users/ada lovelace",
            "/c/users/ada lovelace",
            "c:/users/adalov~",
            "/c/users/adalov~"
        ]
    );
    assert_eq!(
        forms(r"C:\Löwe"),
        ["c:/l\u{fffd}we", "/c/l\u{fffd}we", "c:/lwe~", "/c/lwe~"]
    );
    assert_eq!(forms(r"C:\Users\Ada-Lo_1"), ["c:/users/ada-lo_1", "/c/users/ada-lo_1"]);
}

#[test]
fn a_path_is_folded_to_one_spelling_however_a_file_writes_it() {
    assert_eq!(fold(r"C:\\Users\\Ada"), "c:/users/ada");
    assert_eq!(
        fold("file:///C:/Users/L%C3%B6we/100%25%"),
        "file:/c:/users/l\u{fffd}we/100%%"
    );
    assert_eq!(
        fold("L\u{f6}we Lo\u{308}we Lo\u{308}\u{301}we"),
        "l\u{fffd}we l\u{fffd}we l\u{fffd}we"
    );
    assert_eq!(fold("%zz%4"), "%zz%4");
}

#[test]
fn the_home_folder_is_named_however_a_file_writes_it() -> Result<(), Box<dyn Error>> {
    let lines = [
        r"C:\Users\AdaLöwe\notes",
        r#"let root = "C:\\Users\\AdaLöwe\\code";"#,
        "[plan](file:///C:/Users/AdaL%C3%B6we/plan.md)",
        "C:/Users/AdaLo\u{308}we/plan.md",
        r"C:\Users\ADALWE~1\AppData\Local\Temp",
        "/mnt/c/users/ADALÖWE/notes",
        r"C:\Users\AdaLowe\notes",
        r"C:\Users\Bob\notes",
        "100% of C:/Users",
    ];
    let root = fresh!("folded")?;
    fs::write(root.join("README.md"), format!("{}\n", lines.join("\n")))?;
    assert_eq!(
        found(&root, r"C:\Users\AdaLöwe", &[], &["README.md"]),
        [1, 2, 3, 4, 5, 6].map(|line| format!("README.md:{line}: {HOMED}"))
    );
    Ok(())
}

#[test]
fn a_file_git_ignores_where_the_build_reads_is_named() -> Result<(), Box<dyn Error>> {
    let ignored = [
        "target/",
        "reports/",
        ".idea/",
        "notes.txt",
        "crates/one/src/.labels.rs.swp",
        "crates/one/src/labels.rs",
        "crates/one/src/secret/",
        "xtask/tools/",
        "Cargo.lock",
        "local.toml",
    ];
    assert_eq!(
        listed(&fresh!("ignored")?, ADA, &[(IGNORED, &ignored)]),
        [
            "Cargo.lock",
            "crates/one/src/labels.rs",
            "crates/one/src/secret/",
            "local.toml",
            "xtask/tools/"
        ]
        .map(|path| format!("{path}:1: {HIDDEN}"))
    );
    Ok(())
}

#[test]
fn the_files_session_fails_when_git_cannot_list_the_files() {
    for failing in [UNTRACKED, IGNORED, TRACKED] {
        let (passed, told) = session(Path::new("nowhere"), ADA, &mut |step, _| {
            (*step != failing).then(Vec::new)
        });
        assert!(!passed);
        assert_eq!(
            told,
            [
                "xtask: files",
                "git cannot list the files in nowhere: run the gate in a git checkout, with git on PATH",
                FAILED
            ]
        );
    }
}

#[test]
fn the_files_session_asks_git_in_a_real_repository() -> Result<(), Box<dyn Error>> {
    let repository = fresh!("repository")?;
    git(&repository, &["init", "--quiet"])?;
    for (path, text) in [
        (".gitignore", "/ignored.txt\n/hidden.rs\n"),
        ("ignored.txt", "ignored"),
        ("hidden.rs", "hidden\n"),
        ("open.txt", "open"),
        ("deleted.txt", "deleted\n"),
        ("stray.txt", "stray\n"),
    ] {
        fs::write(repository.join(path), text)?;
    }
    git(&repository, &["add", ".gitignore", "open.txt", "deleted.txt"])?;
    fs::remove_file(repository.join("deleted.txt"))?;
    let (passed, told) = session(&repository, ADA, &mut capture);
    assert!(!passed);
    assert_eq!(
        told,
        [
            "xtask: files".to_owned(),
            format!("hidden.rs:1: {HIDDEN}"),
            "open.txt:1: does not end with a newline: end its last line with one".to_owned(),
            "stray.txt:1: git neither tracks nor ignores it: git add -N stray.txt, or name it in .gitignore".to_owned(),
            FAILED.to_owned()
        ]
    );
    Ok(())
}

#[test]
fn a_capture_holds_what_the_program_wrote_when_it_succeeded() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let step = |program, arguments| Step { program, arguments };
    let version = capture(&step("git", &["--version"]), root);
    assert!(version.is_some_and(|written| written.starts_with(b"git version")));
    assert_eq!(capture(&step("git", &["no-such-command"]), root), None);
    assert_eq!(capture(&step("no-such-program", &[]), root), None);
}

#[test]
fn a_tracked_file_that_cannot_be_read_is_named_and_one_deleted_while_working_passes() -> Result<(), Box<dyn Error>> {
    let root = fresh!("unreadable")?;
    fs::create_dir(root.join("folder.txt"))?;
    let found = found(&root, ADA, &[], &["folder.txt", "deleted.txt"]);
    let [one] = found.as_slice() else {
        return Err(format!("not one finding: {found:?}").into());
    };
    assert!(
        one.starts_with("folder.txt:1: git tracks it, but it cannot be read: "),
        "{one}"
    );
    assert!(
        one.ends_with(": make it a readable file again, or remove it with git rm"),
        "{one}"
    );
    Ok(())
}
