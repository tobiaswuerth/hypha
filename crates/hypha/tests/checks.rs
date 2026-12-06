mod calls;
mod common;
mod hearing;
mod listening;
mod projects;
mod views;

use std::error::Error;
use std::fs;
use std::io::Write;
use std::net::TcpListener;
use std::path::PathBuf;

use calls::call;
use common::{home, hypha};
use hearing::DEADLINE;
use listening::accepted;
use projects::{goal, shown, step};
use serde_json::json;
use sysinfo::{ProcessRefreshKind, ProcessesToUpdate, System, UpdateKind};
use views::{HYPHA, driven, heard_all, heard_until, quit, serve};

fn mine(offset: u32) -> String {
    (1_000_000 + std::process::id() % 500_000 * 2 + offset).to_string()
}

#[cfg(windows)]
fn sleeps(seconds: &str) -> String {
    format!("powershell -NoProfile -Command Start-Sleep -Seconds {seconds}")
}

#[cfg(not(windows))]
fn sleeps(seconds: &str) -> String {
    format!("sleep {seconds}")
}

fn checked(name: &str, check: &str, seconds: &str) -> Result<(PathBuf, String), Box<dyn Error>> {
    let (folder, goal) = goal(name)?;
    let set = hypha(&folder, None)
        .args(["update", &goal, "--check", check])
        .output()?;
    assert!(set.status.success(), "{}", String::from_utf8_lossy(&set.stderr));
    step(&folder, &goal)?;
    driven(&folder, "1")?;
    let limit = hypha(&folder, None)
        .args(["drive", "--check-seconds", seconds])
        .output()?;
    assert!(limit.status.success(), "{}", String::from_utf8_lossy(&limit.stderr));
    Ok((folder, goal))
}

#[test]
fn serve_runs_the_check_of_a_goal_and_marks_the_goal_met_once_it_passes() -> Result<(), Box<dyn Error>> {
    let (folder, goal) = checked("checks-pass", &format!("\"{HYPHA}\" --version"), "60")?;
    let mut view = serve(&folder)?;
    let passed = format!("the check of {goal} passed, so it is met");
    heard_all(&mut view, &[&passed, "a1 concluded "])?;
    assert!(shown(&folder, &goal)?.starts_with(&format!("{goal} goal met ")));
    quit(view)?;
    Ok(())
}

fn told_of(heard: &[String], goal: &str) -> Result<String, Box<dyn Error>> {
    let told = heard
        .iter()
        .find(|line| line.contains(&format!("the check of {goal} ")))
        .ok_or("serve said nothing of the check")?;
    Ok(told.clone())
}

#[cfg(windows)]
fn leaves(count: &str) -> String {
    format!("cmd /c \"start /b ping -n {count} 127.0.0.1 >nul & exit 0\"")
}

#[cfg(not(windows))]
fn leaves(count: &str) -> String {
    format!("sh -c \"sleep {count} & exit 0\"")
}

fn alive(marker: &str) -> Result<bool, Box<dyn Error>> {
    let mut system = System::new()?;
    let kind = ProcessRefreshKind::nothing().with_cmd(UpdateKind::Always);
    system.refresh_processes_specifics(ProcessesToUpdate::All, true, kind);
    Ok(system
        .processes()
        .values()
        .any(|process| process.cmd().iter().any(|word| word.to_string_lossy() == marker)))
}

#[test]
fn a_check_counts_by_its_own_exit_and_ends_what_it_left_behind() -> Result<(), Box<dyn Error>> {
    let left = mine(1);
    let (folder, goal) = checked("checks-leaves", &leaves(&left), "30")?;
    let mut view = serve(&folder)?;
    let heard = heard_all(&mut view, &[&format!("the check of {goal} "), "a1 concluded "])?;
    let told = told_of(&heard, &goal)?;
    assert!(told.contains("passed, so it is met"), "{told}");
    assert!(!alive(&left)?, "the process the check left behind still runs");
    quit(view)?;
    Ok(())
}

#[cfg(not(windows))]
#[test]
fn a_check_that_a_signal_ends_says_so_and_not_that_it_ran_out_of_time() -> Result<(), Box<dyn Error>> {
    let (folder, goal) = checked("checks-signal", "sh -c \"kill -9 $$\"", "60")?;
    let mut view = serve(&folder)?;
    let heard = heard_all(&mut view, &[&format!("the check of {goal} "), "a1 concluded "])?;
    let told = told_of(&heard, &goal)?;
    assert!(told.contains("failed: ended by a signal"), "{told}");
    quit(view)?;
    Ok(())
}

#[test]
fn serve_runs_the_checks_of_each_project_it_drives_and_tells_them_apart() -> Result<(), Box<dyn Error>> {
    let (first, one) = checked("checks-first", &format!("\"{HYPHA}\" --version"), "60")?;
    let (second, other) = checked("checks-second", &format!("\"{HYPHA}\" frobnicate"), "60")?;
    fs::create_dir_all(home(&first))?;
    let listed = format!("{}\n{}\n", first.display(), second.display());
    fs::write(home(&first).join("projects"), listed)?;
    let mut view = serve(&first)?;
    let passed = format!("the check of {one} passed, so it is met");
    let failed = format!("the check of {other} failed: exit 1: error: unrecognized subcommand");
    let mut heard = heard_all(&mut view, &[&passed, &failed])?;
    while heard.iter().filter(|line| line.contains("a1 concluded ")).count() < 2 {
        heard.extend(heard_until(&mut view, "a1 concluded ")?);
    }
    assert!(shown(&first, &one)?.starts_with(&format!("{one} goal met ")));
    assert!(shown(&second, &other)?.starts_with(&format!("{other} goal open ")));
    quit(view)?;
    Ok(())
}

#[cfg(windows)]
fn answering(folder: &std::path::Path, port: u16) -> Result<String, Box<dyn Error>> {
    std::fs::write(
        folder.join("answer.ps1"),
        format!(
            "$client = New-Object System.Net.Sockets.TcpClient('127.0.0.1', {port})\n\
             $reader = New-Object System.IO.StreamReader($client.GetStream())\n\
             $null = $reader.ReadLine()\n\
             exit 0\n"
        ),
    )?;
    Ok("powershell -NoProfile -ExecutionPolicy Bypass -File answer.ps1".to_owned())
}

#[cfg(not(windows))]
fn answering(folder: &std::path::Path, port: u16) -> Result<String, Box<dyn Error>> {
    std::fs::write(
        folder.join("answer.sh"),
        format!("exec 3<>/dev/tcp/127.0.0.1/{port}\nread -r line <&3\nexit 0\n"),
    )?;
    Ok("bash answer.sh".to_owned())
}

#[test]
fn serve_answers_the_view_while_a_check_runs() -> Result<(), Box<dyn Error>> {
    let listener = TcpListener::bind(("127.0.0.1", 0))?;
    let port = listener.local_addr()?.port();
    let (folder, goal) = checked("checks-answers", "placeholder", "20")?;
    let command = answering(&folder, port)?;
    let set = hypha(&folder, None)
        .args(["update", &goal, "--check", &command])
        .output()?;
    assert!(set.status.success(), "{}", String::from_utf8_lossy(&set.stderr));
    let mut view = serve(&folder)?;
    let mut stream = accepted(&listener, "the check to connect", DEADLINE)?;
    let (status, _) = call(view.port, &view.token, "/api/look", &json!({ "folder": folder }))?;
    assert_eq!(status, 200);
    heard_all(&mut view, &["paused after 1 runs, ", "a1 concluded "])?;
    stream.write_all(b"go\n")?;
    let heard = heard_until(&mut view, &format!("the check of {goal} "))?;
    let told = told_of(&heard, &goal)?;
    assert!(told.contains("passed, so it is met"), "{told}");
    quit(view)?;
    Ok(())
}

#[cfg(windows)]
#[test]
fn a_check_runs_with_a_console_of_its_own_without_a_window() -> Result<(), Box<dyn Error>> {
    let (folder, goal) = checked(
        "checks-console",
        "powershell -NoProfile -ExecutionPolicy Bypass -File probe.ps1",
        "60",
    )?;
    std::fs::write(
        folder.join("probe.ps1"),
        "Add-Type -Namespace Probe -Name Console -MemberDefinition '\
         [DllImport(\"kernel32.dll\")] public static extern System.IntPtr GetConsoleWindow(); \
         [DllImport(\"kernel32.dll\")] public static extern uint GetConsoleProcessList(uint[] list, uint count);'\n\
         $list = New-Object 'uint32[]' 64\n\
         $count = [Probe.Console]::GetConsoleProcessList($list, 64)\n\
         $server = (Get-CimInstance Win32_Process -Filter \"ProcessId=$PID\").ParentProcessId\n\
         if ([Probe.Console]::GetConsoleWindow() -ne [System.IntPtr]::Zero) { exit 1 }\n\
         if ($list | Select-Object -First $count | Where-Object { $_ -eq $server }) { exit 2 }\n",
    )?;
    let mut view = serve(&folder)?;
    let heard = heard_until(&mut view, &format!("the check of {goal} "))?;
    let told = heard.last().ok_or("serve said nothing of the check")?;
    assert!(
        told.contains(&format!("the check of {goal} passed, so it is met")),
        "{told}"
    );
    quit(view)?;
    Ok(())
}

#[test]
fn serve_ends_a_check_that_runs_past_its_seconds() -> Result<(), Box<dyn Error>> {
    let slept = mine(0);
    let (folder, goal) = checked("checks-slow", &sleeps(&slept), "1")?;
    let mut view = serve(&folder)?;
    let failed = format!("the check of {goal} failed: ran out of time");
    heard_all(&mut view, &[&failed, "paused after 1 runs, ", "a1 concluded "])?;
    assert!(!alive(&slept)?, "the check that ran out of time still runs");
    assert!(shown(&folder, &goal)?.starts_with(&format!("{goal} goal open ")));
    quit(view)?;
    Ok(())
}
