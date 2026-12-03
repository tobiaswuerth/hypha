mod calls;
mod common;

use std::error::Error;
use std::io::{BufRead, BufReader, Read};
use std::net::TcpListener;
use std::process::Stdio;

use calls::{call, exchange};
use common::{hypha, said};
use hypha_testkit::fresh;
use serde_json::{Value, json};

#[test]
fn hypha_web_prints_its_address_serves_the_project_and_stops_when_asked() -> Result<(), Box<dyn Error>> {
    let folder = fresh!("web")?;
    assert!(hypha(&folder, None).arg("init").output()?.status.success());
    let mut server = hypha(&folder, None)
        .arg("web")
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()?;
    let mut told = BufReader::new(server.stdout.take().ok_or("the view has no output")?);
    let mut line = String::new();
    told.read_line(&mut line)?;
    let address = line
        .split_whitespace()
        .find(|word| word.starts_with("http://"))
        .ok_or(format!("no address in {line:?}"))?;
    assert!(line.starts_with("hypha web: open http://127.0.0.1:"), "{line}");
    let (origin, token) = address.split_once("/#").ok_or("no token in the address")?;
    let port: u16 = origin.rsplit_once(':').ok_or("no port")?.1.parse()?;
    let page = exchange(port, &format!("GET / HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\n\r\n"))?;
    assert_eq!(page.0, 200);
    let (status, seen) = call(port, token, "/api/look", &json!({ "folder": folder }))?;
    assert_eq!(status, 200);
    assert_eq!(seen.get("project"), Some(&json!(folder.display().to_string())));
    let (status, _) = call(port, token, "/api/quit", &json!({}))?;
    assert_eq!(status, 200);
    let mut rest = String::new();
    told.read_to_string(&mut rest)?;
    assert!(server.wait()?.success());
    assert_eq!(rest, format!("stopped the web view on port {port}\n"));
    Ok(())
}

#[test]
fn hypha_web_on_a_port_in_use_fails_and_says_how_to_choose_another() -> Result<(), Box<dyn Error>> {
    let folder = fresh!("web-taken")?;
    let taken = TcpListener::bind(("127.0.0.1", 0))?;
    let port = taken.local_addr()?.port();
    let output = hypha(&folder, None)
        .args(["web", "--port", &port.to_string()])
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

struct View {
    server: std::process::Child,
    told: BufReader<std::process::ChildStdout>,
    port: u16,
    token: String,
}

fn view(folder: &std::path::Path, terminal: &str) -> Result<View, Box<dyn Error>> {
    let mut server = hypha(folder, None)
        .arg("web")
        .env("HYPHA_TERMINAL", terminal)
        .env("HYPHA_COMMAND", "{hypha} web --port 0")
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()?;
    let mut told = BufReader::new(server.stdout.take().ok_or("the view has no output")?);
    let mut line = String::new();
    told.read_line(&mut line)?;
    let address = line
        .split_whitespace()
        .find(|word| word.starts_with("http://"))
        .ok_or(format!("no address in {line:?}"))?;
    let (origin, token) = address.split_once("/#").ok_or("no token in the address")?;
    let port = origin.rsplit_once(':').ok_or("no port")?.1.parse()?;
    Ok(View {
        server,
        told,
        port,
        token: token.to_owned(),
    })
}

fn heard(told: &mut BufReader<std::process::ChildStdout>, wanted: &str) -> Result<(), Box<dyn Error>> {
    let mut line = String::new();
    while !line.starts_with(wanted) {
        line.clear();
        if told.read_line(&mut line)? == 0 {
            return Err(format!("the output ended before {wanted:?}").into());
        }
    }
    Ok(())
}

fn quit(mut view: View) -> Result<(), Box<dyn Error>> {
    let (status, _) = call(view.port, &view.token, "/api/quit", &json!({}))?;
    assert_eq!(status, 200);
    let mut rest = String::new();
    view.told.read_to_string(&mut rest)?;
    assert!(view.server.wait()?.success());
    Ok(())
}

#[test]
fn hypha_web_starts_an_agent_in_a_terminal_and_stops_it() -> Result<(), Box<dyn Error>> {
    let folder = fresh!("web-agents")?;
    assert!(hypha(&folder, None).arg("init").output()?.status.success());
    let mut view = view(&folder, "{hypha} run {name} -- {command}")?;
    let body = json!({ "folder": folder, "name": "a" });
    let (status, started) = call(view.port, &view.token, "/api/run", &body)?;
    assert_eq!(status, 200, "{started}");
    let text = started.get("text").and_then(Value::as_str).unwrap_or_default();
    assert!(text.starts_with("started a in a new terminal: it runs "), "{text}");
    heard(&mut view.told, "running a: ")?;
    let (status, asked) = call(view.port, &view.token, "/api/stop", &body)?;
    assert_eq!(status, 200, "{asked}");
    heard(&mut view.told, "stopped a: hypha stop ended its command")?;
    quit(view)
}

#[test]
fn hypha_web_says_how_to_choose_a_terminal_when_none_opens() -> Result<(), Box<dyn Error>> {
    let folder = fresh!("web-no-terminal")?;
    assert!(hypha(&folder, None).arg("init").output()?.status.success());
    let view = view(&folder, "hypha-no-such-terminal {name}")?;
    let (status, refused) = call(
        view.port,
        &view.token,
        "/api/run",
        &json!({ "folder": folder, "name": "a" }),
    )?;
    assert_eq!(status, 422);
    let error = refused.get("error").and_then(Value::as_str).unwrap_or_default();
    assert!(error.starts_with("the terminal did not open: "), "{error}");
    quit(view)
}
