mod calls;
mod common;
mod hearing;
mod listening;
mod projects;
mod tree;
mod views;

use std::error::Error;
use std::fs;
use std::net::TcpListener;
use std::path::Path;
use std::process::{Command, Output, Stdio};
use std::sync::mpsc;
use std::thread;

use calls::{call, exchange};
use common::{home, hypha, said};
use hearing::DEADLINE;
#[cfg(windows)]
use hearing::Heard;
use hypha_testkit::fresh;
#[cfg(windows)]
use listening::accepted;
use projects::{goal, shown, step};
use serde_json::{Value, json};
use tree::Tree;
#[cfg(windows)]
use tree::{answered, called, left};
#[cfg(windows)]
use views::drive;
use views::{driven, heard_all, heard_until, quit, serve, view};

const PROJECTS: &str = "projects";
const MOST_LOOKS: usize = 500;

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
fn without_hypha_home_or_with_it_blank_the_list_is_in_the_config_folder_of_the_user() -> Result<(), Box<dyn Error>> {
    let (folder, _) = goal("serve-usual")?;
    let variable = if cfg!(windows) { "USERPROFILE" } else { "HOME" };
    let cases = [
        ("serve-usual-user", None),
        ("serve-usual-empty", Some("")),
        ("serve-usual-blank", Some("  ")),
    ];
    for (name, given) in cases {
        let user = fresh!(name)?;
        let mut command = hypha(&folder, None);
        if let Some(home) = given {
            command.env("HYPHA_HOME", home);
        } else {
            command.env_remove("HYPHA_HOME");
        }
        let view = view(
            command
                .env(variable, &user)
                .args(["serve", "--every", "1"])
                .stdout(Stdio::piped())
                .spawn()?,
        )?;
        quit(view)?;
        assert!(
            lists(&user.join(".config").join("hypha").join(PROJECTS), &folder)?,
            "{name}"
        );
    }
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
    let mut tree = Tree::start(&folder, true)?;
    let view = serve(&folder)?;
    let trace = || {
        call(
            view.port,
            &view.token,
            "/api/trace",
            &json!({ "folder": folder, "run": 1 }),
        )
    };
    let mut live = Value::Null;
    for _ in 0..MOST_LOOKS {
        let (status, seen) = trace()?;
        assert_eq!(status, 200);
        live = seen;
        if live
            .get("processes")
            .and_then(Value::as_array)
            .is_some_and(|listed| listed.len() >= 2)
        {
            break;
        }
    }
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
    assert!(tree.finish()?.0);
    let (status, ended) = trace()?;
    assert_eq!((status, ended.get("processes")), (200, Some(&json!([]))));
    quit(view)?;
    Ok(())
}

#[cfg(windows)]
#[test]
fn a_serve_that_dies_takes_the_agents_it_started_with_it() -> Result<(), Box<dyn Error>> {
    let (folder, goal) = goal("serve-died")?;
    step(&folder, &goal)?;
    let (listener, words) = called(&folder, true)?;
    drive(&folder, &words.join(" "), "1")?;
    let mut view = serve(&folder)?;
    let mut told = answered(&listener)?;
    view.server.kill()?;
    view.server.wait()?;
    assert_eq!(
        left(&mut told)?,
        Vec::<String>::new(),
        "an agent outlived the serve that started it"
    );
    Ok(())
}

#[cfg(windows)]
#[test]
fn an_agent_that_serve_starts_has_a_console_of_its_own_without_a_window() -> Result<(), Box<dyn Error>> {
    let (folder, goal) = goal("serve-console")?;
    step(&folder, &goal)?;
    let listener = TcpListener::bind(("127.0.0.1", 0))?;
    let port = listener.local_addr()?.port();
    let script = format!(
        "Add-Type -Namespace Probe -Name Console -MemberDefinition '\
         [DllImport(\"kernel32.dll\")] public static extern System.IntPtr GetConsoleWindow(); \
         [DllImport(\"kernel32.dll\")] public static extern uint GetConsoleProcessList(uint[] list, uint count);'\n\
         $list = New-Object 'uint32[]' 64\n\
         $count = [Probe.Console]::GetConsoleProcessList($list, 64)\n\
         $client = New-Object System.Net.Sockets.TcpClient('127.0.0.1', {port})\n\
         $writer = New-Object System.IO.StreamWriter($client.GetStream())\n\
         $writer.WriteLine('window ' + [Probe.Console]::GetConsoleWindow())\n\
         $writer.WriteLine('attached ' + (($list | Select-Object -First $count) -join ' '))\n\
         $writer.Close()\n"
    );
    fs::write(folder.join("console.ps1"), script)?;
    drive(
        &folder,
        "powershell -NoProfile -ExecutionPolicy Bypass -File console.ps1 {file}",
        "1",
    )?;
    let view = serve(&folder)?;
    let stream = accepted(&listener, "the agent to connect", DEADLINE)?;
    let mut told = Heard::new(stream, DEADLINE);
    let lines = told.collect("the agent to tell its window and console", |lines| lines.len() >= 2)?;
    let [window, attached] = lines.as_slice() else {
        return Err("the agent told more than its window and console".into());
    };
    let server = view.server.id().to_string();
    assert_eq!(window.as_str(), "window 0", "{attached}");
    assert!(
        !attached.split_whitespace().any(|pid| pid == server),
        "the agent shares the console of serve: {attached}"
    );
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

#[test]
fn serve_without_any_home_says_how_to_set_one_and_writes_nothing_into_its_folder() -> Result<(), Box<dyn Error>> {
    let (folder, _) = goal("serve-homeless")?;
    let before: Vec<_> = fs::read_dir(&folder)?
        .flatten()
        .map(|entry| entry.file_name())
        .collect();
    let variable = if cfg!(windows) { "USERPROFILE" } else { "HOME" };
    let mut command = hypha(&folder, None);
    command
        .env("HYPHA_HOME", "")
        .env_remove(variable)
        .args(["serve", "--port", "0"]);
    let (served, _, complained) = said(&ended(command)?);
    assert!(!served, "{complained}");
    assert!(
        complained.contains("no home folder keeps the projects hypha serve lists: set HYPHA_HOME to a folder"),
        "{complained}"
    );
    let after: Vec<_> = fs::read_dir(&folder)?
        .flatten()
        .map(|entry| entry.file_name())
        .collect();
    assert_eq!(after, before);
    Ok(())
}

fn ended(mut command: Command) -> Result<Output, Box<dyn Error>> {
    let (sender, receiver) = mpsc::channel();
    thread::spawn(move || sender.send(command.output()));
    Ok(receiver.recv_timeout(DEADLINE)??)
}

#[test]
fn serve_in_a_project_whose_store_cannot_be_opened_fails_and_says_why() -> Result<(), Box<dyn Error>> {
    let (folder, _) = goal("serve-damaged")?;
    let kept = folder.join(".hypha");
    fs::remove_dir_all(&kept)?;
    fs::create_dir(&kept)?;
    fs::write(kept.join("store.db"), "not a database")?;
    let mut command = hypha(&folder, None);
    command.args(["serve", "--port", "0"]);
    let (served, _, complained) = said(&ended(command)?);
    assert!(!served, "{complained}");
    assert!(complained.contains("store.db"), "{complained}");
    assert!(!home(&folder).join(PROJECTS).exists());
    Ok(())
}
