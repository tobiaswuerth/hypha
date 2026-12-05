use core::time::Duration;
use std::error::Error;
use std::io::{Read, Write};
use std::net::{Shutdown, TcpStream};
use std::path::PathBuf;
use std::sync::mpsc;
use std::thread;

use hypha_app::{Arguments, CLI_LEASE_SECONDS, Call, INIT, Setting, Spawned, perform};
use hypha_domain::answers::Code;
use hypha_testkit::fresh;
use hypha_web::{LOOPBACK, Pulse, open};
use serde_json::{Value, json};

type Answered = Result<(u16, String), String>;

const DEADLINE: Duration = Duration::from_secs(120);

fn clock() -> i64 {
    100_000
}

fn entropy() -> u64 {
    42
}

fn listing() -> Vec<Spawned> {
    Vec::new()
}

fn port_of(address: &str) -> Result<u16, Box<dyn Error>> {
    let origin = address.split_once("/#").map_or(address, |(origin, _)| origin);
    let port = origin.rsplit_once(':').ok_or("no port in the address")?.1;
    Ok(port.parse()?)
}

fn exchange(port: u16, parts: &[&str], half: bool) -> Answered {
    let mut stream = TcpStream::connect((LOOPBACK, port)).map_err(|error| error.to_string())?;
    stream
        .set_read_timeout(Some(DEADLINE))
        .map_err(|error| error.to_string())?;
    for part in parts {
        stream.write_all(part.as_bytes()).map_err(|error| error.to_string())?;
        stream.flush().map_err(|error| error.to_string())?;
    }
    if half {
        stream.shutdown(Shutdown::Write).map_err(|error| error.to_string())?;
    }
    let mut answer = String::new();
    stream.read_to_string(&mut answer).map_err(|error| error.to_string())?;
    let (head, body) = answer.split_once("\r\n\r\n").ok_or(format!("no head in {answer:?}"))?;
    let status = head.split(' ').nth(1).ok_or("no status")?;
    Ok((status.parse().map_err(|_| "no number")?, body.to_owned()))
}

fn client(port: u16, token: &str) -> Vec<Answered> {
    let host = format!("Host: {LOOPBACK}:{port}\r\n");
    let called = |path: &str, body: &str| {
        let head = format!(
            "POST {path} HTTP/1.1\r\n{host}Authorization: Bearer {token}\r\nContent-Length: {}\r\n\r\n",
            body.len()
        );
        exchange(port, &[&head, body], false)
    };
    vec![
        exchange(
            port,
            &[&format!("GET / HTTP/1.1\r\n{host}Connection: keep-alive\r\n\r\n")],
            false,
        ),
        exchange(port, &[&format!("GET /app.js HTTP/1.1\r\n{host}")], true),
        called("/api/hello", "{}"),
        called("/api/quit", "{}"),
    ]
}

#[test]
fn the_view_answers_on_the_loopback_until_it_is_stopped() -> Result<(), Box<dyn Error>> {
    let folder = fresh!("served")?;
    let web = open(folder.clone(), folder.join("projects.txt"), 0, clock, entropy, listing)?;
    let address = web.address();
    let port = port_of(&address)?;
    let token = address.split_once("/#").ok_or("no token in the address")?.1.to_owned();
    assert_eq!(address, format!("http://{LOOPBACK}:{port}/#{token}"));
    assert_eq!(token, format!("{:016x}{:016x}", 42, 42));
    let asking = thread::spawn(move || client(port, &token));
    let said = web.serve()?;
    let answers = asking.join().map_err(|_| "the client broke off")?;
    let statuses: Vec<u16> = answers
        .iter()
        .map(|answer| answer.as_ref().map_or(0, |(status, _)| *status))
        .collect();
    assert_eq!(statuses, [200, 400, 200, 200], "{answers:?}");
    let page = answers.first().ok_or("no page")?.as_ref().map_err(String::clone)?;
    assert!(page.1.starts_with("<!doctype html>"));
    assert_eq!(said, format!("stopped the web view on port {port}\n"));
    Ok(())
}

#[test]
fn a_port_in_use_is_refused_with_how_to_choose_another() -> Result<(), Box<dyn Error>> {
    let folder = fresh!("taken")?;
    let first = open(folder.clone(), folder.join("projects.txt"), 0, clock, entropy, listing)?;
    let port = port_of(&first.address())?;
    let failure = open(
        folder.clone(),
        folder.join("projects.txt"),
        port,
        clock,
        entropy,
        listing,
    )
    .err()
    .ok_or("two views listen on one port")?;
    assert_eq!(failure.code, Code::Protocol);
    assert!(
        failure
            .message
            .starts_with(&format!("the web view cannot listen on {LOOPBACK}:{port}: "))
    );
    assert!(
        failure
            .message
            .ends_with(": pass another --port, or 0 for any free one")
    );
    drop(first);
    Ok(())
}

fn quit(port: u16, token: &str) -> Answered {
    let head = format!(
        "POST /api/quit HTTP/1.1\r\nHost: {LOOPBACK}:{port}\r\nAuthorization: Bearer {token}\r\nContent-Length: 2\r\n\r\n"
    );
    exchange(port, &[&head, "{}"], false)
}

#[test]
fn a_pulse_beats_again_and_again_while_the_view_serves() -> Result<(), Box<dyn Error>> {
    let folder = fresh!("pulsed")?;
    let web = open(folder.clone(), folder.join("projects.txt"), 0, clock, entropy, listing)?;
    let address = web.address();
    let port = port_of(&address)?;
    let token = address.split_once("/#").ok_or("no token in the address")?.1.to_owned();
    let (beats, heard) = mpsc::channel();
    let asking = thread::spawn(move || {
        let waited: Vec<bool> = (0..3).map(|_| heard.recv_timeout(DEADLINE).is_ok()).collect();
        (waited, quit(port, &token))
    });
    let pulse = Pulse {
        every: Duration::ZERO,
        beat: Box::new(move || {
            beats.send(()).ok();
        }),
    };
    let said = web.pulsed(pulse)?;
    let (waited, stopped) = asking.join().map_err(|_| "the client broke off")?;
    assert_eq!(waited, [true, true, true]);
    assert_eq!(stopped.map(|(status, _)| status), Ok(200));
    assert_eq!(said, format!("stopped the web view on port {port}\n"));
    Ok(())
}

fn beat_of(seen: &Value) -> Option<Value> {
    seen.pointer("/flow/nodes")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .flat_map(|node| node.get("limits").and_then(Value::as_array).into_iter().flatten())
        .find(|bound| bound.get("key") == Some(&json!("beat")))
        .and_then(|bound| bound.get("value").cloned())
}

#[test]
fn the_flow_shows_the_beat_the_scheduler_was_started_with_and_none_without_one() -> Result<(), Box<dyn Error>> {
    let folder = fresh!("beat-shown")?;
    let setting = Setting {
        directory: folder.clone(),
        agent: None,
        role: None,
        lease: CLI_LEASE_SECONDS,
        run_end: None,
        home: PathBuf::new(),
    };
    perform(&INIT, &Call::new(setting, 1, 1, Arguments::default()))?;
    let mut shown = Vec::new();
    for every in [Some(Duration::from_secs(2)), None] {
        let web = open(folder.clone(), folder.join("projects.txt"), 0, clock, entropy, listing)?;
        let address = web.address();
        let port = port_of(&address)?;
        let token = address.split_once("/#").ok_or("no token in the address")?.1.to_owned();
        let body = json!({ "folder": folder }).to_string();
        let asking = thread::spawn(move || {
            let head = format!(
                "POST /api/flow HTTP/1.1\r\nHost: {LOOPBACK}:{port}\r\nAuthorization: Bearer {token}\r\nContent-Length: {}\r\n\r\n",
                body.len()
            );
            let flowed = exchange(port, &[&head, &body], false);
            quit(port, &token).ok();
            flowed
        });
        match every {
            Some(every) => web.pulsed(Pulse {
                every,
                beat: Box::new(|| {}),
            })?,
            None => web.serve()?,
        };
        let (status, body) = asking.join().map_err(|_| "the client broke off")??;
        assert_eq!(status, 200, "{body}");
        shown.push(beat_of(&serde_json::from_str(&body)?));
    }
    assert_eq!(shown, [Some(json!(2)), Some(json!(0))]);
    Ok(())
}
