mod calls;
mod common;
mod projects;
mod tree;

use std::error::Error;
use std::fs;
use std::io::{BufRead, BufReader, Read};
use std::net::TcpListener;
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdout, Stdio};

use calls::{call, exchange};
use common::{home, hypha, said};
use hypha_testkit::fresh;
use projects::{added, goal, shown, step};
use serde_json::{Value, json};
use tree::Tree;

const HYPHA: &str = env!("CARGO_BIN_EXE_hypha");
const MOST_LINES: usize = 400;
const PROJECTS: &str = "projects";

struct View {
    server: Child,
    told: BufReader<ChildStdout>,
    port: u16,
    token: String,
}

fn view(mut server: Child) -> Result<View, Box<dyn Error>> {
    let mut told = BufReader::new(server.stdout.take().ok_or("the server has no output")?);
    let mut line = String::new();
    told.read_line(&mut line)?;
    let address = line
        .split_whitespace()
        .find(|word| word.starts_with("http://"))
        .ok_or(format!("no address in {line:?}"))?;
    assert!(line.starts_with("hypha serve: open http://127.0.0.1:"), "{line}");
    let (origin, token) = address.split_once("/#").ok_or("no token in the address")?;
    let port = origin.rsplit_once(':').ok_or("no port")?.1.parse()?;
    Ok(View {
        server,
        told,
        port,
        token: token.to_owned(),
    })
}

fn serve(folder: &Path) -> Result<View, Box<dyn Error>> {
    view(
        hypha(folder, None)
            .args(["serve", "--every", "1"])
            .stdout(Stdio::piped())
            .spawn()?,
    )
}

fn heard_until(view: &mut View, wanted: &str) -> Result<Vec<String>, Box<dyn Error>> {
    heard_all(view, &[wanted])
}

fn heard_all(view: &mut View, wanted: &[&str]) -> Result<Vec<String>, Box<dyn Error>> {
    let mut heard: Vec<String> = Vec::new();
    for line in view.told.by_ref().lines().take(MOST_LINES) {
        heard.push(line?);
        if wanted.iter().all(|text| heard.iter().any(|line| line.contains(text))) {
            return Ok(heard);
        }
    }
    Err(format!("{wanted:?} did not all come in {heard:?}").into())
}

fn quit(mut view: View) -> Result<String, Box<dyn Error>> {
    let (status, _) = call(view.port, &view.token, "/api/quit", &json!({}))?;
    assert_eq!(status, 200);
    let mut rest = String::new();
    view.told.read_to_string(&mut rest)?;
    assert!(view.server.wait()?.success());
    assert!(
        rest.ends_with(&format!("stopped the web view on port {}\n", view.port)),
        "{rest}"
    );
    Ok(rest)
}

fn driven(folder: &Path, runs: &str) -> Result<(), Box<dyn Error>> {
    let command = format!("{HYPHA} conclude --finding Settled --refs {{file}}");
    let set = hypha(folder, None)
        .args(["drive", "--command", &command, "--runs", runs, "--start"])
        .output()?;
    assert!(set.status.success(), "{}", String::from_utf8_lossy(&set.stderr));
    Ok(())
}

#[test]
fn serve_prints_its_address_serves_the_page_and_stops_when_asked() -> Result<(), Box<dyn Error>> {
    let (folder, _) = goal("serve-views")?;
    let view = serve(&folder)?;
    let page = exchange(
        view.port,
        &format!("GET / HTTP/1.1\r\nHost: 127.0.0.1:{}\r\n\r\n", view.port),
    )?;
    assert_eq!(page.0, 200);
    let (status, seen) = call(view.port, &view.token, "/api/look", &json!({ "folder": folder }))?;
    assert_eq!(status, 200);
    assert_eq!(seen.get("project"), Some(&json!(folder.display().to_string())));
    let port = view.port;
    assert_eq!(quit(view)?, format!("stopped the web view on port {port}\n"));
    Ok(())
}

#[test]
fn serve_in_a_folder_without_a_project_serves_the_view_and_lists_nothing() -> Result<(), Box<dyn Error>> {
    let folder = fresh!("serve-bare")?;
    let view = serve(&folder)?;
    let port = view.port;
    assert_eq!(quit(view)?, format!("stopped the web view on port {port}\n"));
    assert!(!home(&folder).join(PROJECTS).exists());
    Ok(())
}

fn lists(registry: &Path, folder: &Path) -> Result<bool, Box<dyn Error>> {
    let listed = fs::read_to_string(registry)?;
    let lines: Vec<&str> = listed.lines().collect();
    let [only] = lines.as_slice() else {
        return Ok(false);
    };
    Ok(fs::canonicalize(only)? == fs::canonicalize(folder)?)
}

#[test]
fn serve_puts_the_folder_it_starts_in_on_the_list_of_projects() -> Result<(), Box<dyn Error>> {
    let (folder, _) = goal("serve-lists")?;
    quit(serve(&folder)?)?;
    assert!(lists(&home(&folder).join(PROJECTS), &folder)?);
    Ok(())
}

#[test]
fn without_hypha_home_the_list_is_in_the_config_folder_of_the_user() -> Result<(), Box<dyn Error>> {
    let (folder, _) = goal("serve-usual")?;
    let user = fresh!("serve-usual-user")?;
    let variable = if cfg!(windows) { "USERPROFILE" } else { "HOME" };
    let view = view(
        hypha(&folder, None)
            .env_remove("HYPHA_HOME")
            .env(variable, &user)
            .args(["serve", "--every", "1"])
            .stdout(Stdio::piped())
            .spawn()?,
    )?;
    quit(view)?;
    assert!(lists(&user.join(".config").join("hypha").join(PROJECTS), &folder)?);
    Ok(())
}

#[test]
fn serve_starts_a_fresh_agent_for_each_job_and_pauses_when_its_runs_are_spent() -> Result<(), Box<dyn Error>> {
    let (folder, goal) = goal("serve-works")?;
    let task = step(&folder, &goal)?;
    driven(&folder, "2")?;
    let mut view = serve(&folder)?;
    let heard = heard_all(&mut view, &["a2 settled", "paused after 2 runs, "])?;
    let spelled = heard
        .iter()
        .find_map(|line| line.strip_prefix("hypha serve: ")?.strip_suffix(": started a1"))
        .ok_or("the server started no agent")?;
    assert_eq!(fs::canonicalize(spelled)?, fs::canonicalize(&folder)?);
    let notice = |text: &str| format!("hypha serve: {spelled}: {text}");
    assert!(heard.contains(&notice("started a1")), "{heard:?}");
    assert!(heard.contains(&notice("started a2")), "{heard:?}");
    assert!(
        heard
            .iter()
            .any(|line| line.starts_with(&notice("paused after 2 runs, "))),
        "{heard:?}"
    );
    assert!(heard.contains(&format!("a1 concluded {task}")), "{heard:?}");
    assert!(shown(&folder, &task)?.starts_with(&format!("{task} task done ")));
    quit(view)?;
    Ok(())
}

#[test]
fn serve_says_when_an_agent_cannot_start_in_the_folder_of_a_project() -> Result<(), Box<dyn Error>> {
    let (project, goal) = goal("serve-lost")?;
    step(&project, &goal)?;
    driven(&project, "2")?;
    let folder = fresh!("serve-lost-view")?;
    let lost = project.join("missing");
    fs::create_dir_all(home(&folder))?;
    fs::write(home(&folder).join(PROJECTS), format!("{}\n", lost.display()))?;
    let mut view = serve(&folder)?;
    let heard = heard_until(&mut view, "a1 did not start: ")?;
    let notice = format!("hypha serve: {}: a1 did not start: ", lost.display());
    assert!(heard.iter().any(|line| line.starts_with(&notice)), "{heard:?}");
    quit(view)?;
    Ok(())
}

#[test]
fn serve_starts_nobody_for_a_project_whose_scheduler_is_off() -> Result<(), Box<dyn Error>> {
    let (folder, goal) = goal("serve-off")?;
    let task = step(&folder, &goal)?;
    driven(&folder, "2")?;
    assert!(
        hypha(&folder, None)
            .args(["drive", "--pause"])
            .output()?
            .status
            .success()
    );
    let view = serve(&folder)?;
    let port = view.port;
    assert_eq!(quit(view)?, format!("stopped the web view on port {port}\n"));
    assert!(shown(&folder, &task)?.starts_with(&format!("{task} task open ")));
    Ok(())
}

#[test]
fn the_view_lists_the_processes_of_a_running_command_until_it_ends() -> Result<(), Box<dyn Error>> {
    let (folder, goal) = goal("serve-processes")?;
    step(&folder, &goal)?;
    let mut tree = Tree::start(&folder)?;
    let view = serve(&folder)?;
    let trace = || {
        call(
            view.port,
            &view.token,
            "/api/trace",
            &json!({ "folder": folder, "run": 1 }),
        )
    };
    let (status, live) = trace()?;
    assert_eq!(status, 200);
    let listed = live
        .get("processes")
        .and_then(Value::as_array)
        .ok_or("the trace lists no processes")?;
    assert!(listed.len() >= 2, "{live}");
    let pids: Vec<Option<u64>> = listed
        .iter()
        .map(|one| one.get("pid").and_then(Value::as_u64))
        .collect();
    for (at, one) in listed.iter().enumerate() {
        let parent = one.get("parent").and_then(Value::as_u64);
        assert!(pids.contains(&parent) == (at > 0), "{live}");
        assert!(
            one.get("name")
                .and_then(Value::as_str)
                .is_some_and(|name| !name.is_empty())
        );
        assert!(one.get("seconds").is_some_and(Value::is_u64), "{live}");
    }
    let (asked, told, _) = said(&hypha(&folder, None).args(["stop", "a"]).output()?);
    assert!(asked, "{told}");
    assert_eq!(tree.rest()?, Vec::<String>::new());
    assert!(tree.finish()?.status.success());
    let (status, ended) = trace()?;
    assert_eq!((status, ended.get("processes")), (200, Some(&json!([]))));
    quit(view)?;
    Ok(())
}

fn checked(name: &str, check: &str, seconds: &str) -> Result<(PathBuf, String), Box<dyn Error>> {
    let folder = fresh!(name)?;
    assert!(hypha(&folder, None).arg("init").output()?.status.success());
    let goal = added(
        &folder,
        &["goal", "Ship it", "--criterion", "its check passes", "--check", check],
    )?;
    driven(&folder, "1")?;
    let limit = hypha(&folder, None)
        .args(["drive", "--check-seconds", seconds])
        .output()?;
    assert!(limit.status.success(), "{}", String::from_utf8_lossy(&limit.stderr));
    Ok((folder, goal))
}

#[cfg(windows)]
const SLEEPS: &str = "powershell -NoProfile -Command Start-Sleep -Seconds 30";

#[cfg(not(windows))]
const SLEEPS: &str = "sleep 30";

#[test]
fn serve_runs_the_check_of_a_goal_and_marks_the_goal_met_once_it_passes() -> Result<(), Box<dyn Error>> {
    let (folder, goal) = checked("serve-checked", &format!("\"{HYPHA}\" --version"), "60")?;
    let mut view = serve(&folder)?;
    heard_until(&mut view, &format!("the check of {goal} passed, so it is met"))?;
    assert!(shown(&folder, &goal)?.starts_with(&format!("{goal} goal met ")));
    quit(view)?;
    Ok(())
}

#[test]
fn serve_ends_a_check_that_runs_past_its_seconds() -> Result<(), Box<dyn Error>> {
    let (folder, goal) = checked("serve-slow-check", SLEEPS, "1")?;
    let mut view = serve(&folder)?;
    let failed = format!("the check of {goal} failed: ran out of time");
    heard_all(&mut view, &[&failed, "paused after 1 runs, "])?;
    assert!(shown(&folder, &goal)?.starts_with(&format!("{goal} goal open ")));
    quit(view)?;
    Ok(())
}

#[test]
fn serve_on_a_port_in_use_fails_and_says_how_to_choose_another() -> Result<(), Box<dyn Error>> {
    let folder = fresh!("serve-taken")?;
    let taken = TcpListener::bind(("127.0.0.1", 0))?;
    let port = taken.local_addr()?.port();
    let output = hypha(&folder, None)
        .args(["serve", "--port", &port.to_string()])
        .output()?;
    let (succeeded, told, complained) = said(&output);
    assert!(!succeeded && told.is_empty());
    assert!(
        complained.starts_with(&format!("error: the web view cannot listen on 127.0.0.1:{port}: ")),
        "{complained}"
    );
    assert!(
        complained
            .trim_end()
            .ends_with("pass another --port, or 0 for any free one [protocol]")
    );
    drop(taken);
    Ok(())
}
