mod calls;
mod common;
mod projects;

use std::error::Error;
use std::io::{BufRead, BufReader, Read};
use std::process::Stdio;

use calls::call;
use common::{hypha, said};
use hypha_testkit::fresh;
use projects::{goal, shown, step};
use serde_json::json;

const HYPHA: &str = env!("CARGO_BIN_EXE_hypha");
const MOST_LINES: usize = 400;

fn door(line: &str) -> Result<(u16, String), Box<dyn Error>> {
    let address = line
        .split_whitespace()
        .find(|word| word.starts_with("http://"))
        .ok_or(format!("no address in {line:?}"))?;
    let (origin, token) = address.split_once("/#").ok_or("no token in the address")?;
    let port = origin.rsplit_once(':').ok_or("no port")?.1.parse()?;
    Ok((port, token.to_owned()))
}

#[test]
fn serve_starts_a_fresh_agent_for_each_job_and_pauses_when_its_runs_are_spent() -> Result<(), Box<dyn Error>> {
    let (folder, goal) = goal("serve-works")?;
    let task = step(&folder, &goal)?;
    let mut server = hypha(&folder, None)
        .args(["serve", "--every", "1", "--runs", "2", "--", HYPHA])
        .args(["conclude", "--finding", "The stand-in concluded", "--refs", "{file}"])
        .stdout(Stdio::piped())
        .spawn()?;
    let mut told = BufReader::new(server.stdout.take().ok_or("the server has no output")?);
    let mut first = String::new();
    told.read_line(&mut first)?;
    assert!(first.starts_with("hypha serve: open http://127.0.0.1:"), "{first}");
    let (port, token) = door(&first)?;
    let mut heard = Vec::new();
    for line in told.by_ref().lines().take(MOST_LINES) {
        let line = line?;
        let paused = line.starts_with("hypha serve: paused after 2 runs, with work left: ");
        heard.push(line);
        if paused {
            break;
        }
    }
    let starts = heard.iter().filter(|line| *line == "hypha serve: started w1").count();
    assert_eq!(starts, 2, "{heard:?}");
    assert!(heard.contains(&format!("w1 concluded {task}")), "{heard:?}");
    assert!(heard.contains(&"w1 added nothing to the plan".to_owned()), "{heard:?}");
    assert!(shown(&folder, &task)?.starts_with(&format!("{task} task done ")));
    let (status, _) = call(port, &token, "/api/quit", &json!({}))?;
    assert_eq!(status, 200);
    let mut rest = String::new();
    told.read_to_string(&mut rest)?;
    assert!(server.wait()?.success());
    assert!(
        rest.ends_with(&format!("stopped the web view on port {port}\n")),
        "{rest}"
    );
    Ok(())
}

#[test]
fn serve_without_a_command_serves_the_view_and_starts_nobody() -> Result<(), Box<dyn Error>> {
    let (folder, goal) = goal("serve-views")?;
    let task = step(&folder, &goal)?;
    let mut server = hypha(&folder, None)
        .args(["serve", "--every", "1"])
        .stdout(Stdio::piped())
        .spawn()?;
    let mut told = BufReader::new(server.stdout.take().ok_or("the server has no output")?);
    let mut first = String::new();
    told.read_line(&mut first)?;
    let (port, token) = door(&first)?;
    let (status, seen) = call(port, &token, "/api/look", &json!({ "folder": folder }))?;
    assert_eq!(status, 200);
    assert_eq!(seen.get("project"), Some(&json!(folder.display().to_string())));
    let (status, _) = call(port, &token, "/api/quit", &json!({}))?;
    assert_eq!(status, 200);
    let mut rest = String::new();
    told.read_to_string(&mut rest)?;
    assert!(server.wait()?.success());
    assert_eq!(rest, format!("stopped the web view on port {port}\n"));
    assert!(shown(&folder, &task)?.starts_with(&format!("{task} task open ")));
    Ok(())
}

#[test]
fn serve_refuses_a_command_that_takes_no_brief() -> Result<(), Box<dyn Error>> {
    let folder = fresh!("serve-unbriefed")?;
    let (served, told, complained) = said(
        &hypha(&folder, None)
            .args(["serve", "--", HYPHA, "--version"])
            .output()?,
    );
    assert!(!served && told.is_empty());
    assert!(
        complained.starts_with("error: the command takes no brief: put {brief} where "),
        "{complained}"
    );
    Ok(())
}
