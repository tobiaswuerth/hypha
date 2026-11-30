use std::error::Error;
use std::io::{BufRead, BufReader, Write};
use std::path::Path;
use std::process::{Child, ChildStdin, ChildStdout, Command, Stdio};

use hypha_app::VERBS;
use hypha_testkit::fresh;
use serde_json::{Value, json};

const BASE: &str = env!("CARGO_TARGET_TMPDIR");

struct Client {
    server: Child,
    requests: ChildStdin,
    answers: BufReader<ChildStdout>,
    asked: u64,
}

fn connect(folder: &Path) -> Result<Client, Box<dyn Error>> {
    let mut server = Command::new(env!("CARGO_BIN_EXE_hypha"))
        .arg("mcp")
        .current_dir(folder)
        .env("HYPHA_AGENT", "a")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()?;
    let requests = server.stdin.take().ok_or("the server has no input")?;
    let answers = BufReader::new(server.stdout.take().ok_or("the server has no output")?);
    Ok(Client {
        server,
        requests,
        answers,
        asked: 0,
    })
}

fn ask(client: &mut Client, method: &str, params: &Value) -> Result<Value, Box<dyn Error>> {
    client.asked += 1;
    writeln!(
        client.requests,
        "{}",
        json!({"jsonrpc": "2.0", "id": client.asked, "method": method, "params": params})
    )?;
    loop {
        let mut line = String::new();
        if client.answers.read_line(&mut line)? == 0 {
            return Err("the server hung up".into());
        }
        let answer: Value = serde_json::from_str(&line)?;
        if answer["id"] == client.asked {
            return Ok(answer["result"].clone());
        }
    }
}

fn greet(client: &mut Client) -> Result<Value, Box<dyn Error>> {
    let greeting = json!({
        "protocolVersion": "2025-06-18",
        "capabilities": {},
        "clientInfo": {"name": "test", "version": "0"},
    });
    let greeted = ask(client, "initialize", &greeting)?;
    writeln!(
        client.requests,
        "{}",
        json!({"jsonrpc": "2.0", "method": "notifications/initialized"})
    )?;
    Ok(greeted)
}

fn leave(client: Client) -> Result<(bool, String), Box<dyn Error>> {
    drop(client.requests);
    let output = client.server.wait_with_output()?;
    Ok((
        output.status.success(),
        String::from_utf8_lossy(&output.stderr).into_owned(),
    ))
}

#[test]
fn the_server_names_itself_and_lists_the_agents_verbs_of_the_table() -> Result<(), Box<dyn Error>> {
    let mut client = connect(&fresh(BASE, "listing")?)?;
    let greeted = greet(&mut client)?;
    assert_eq!(greeted["serverInfo"]["name"], "hypha");
    assert_eq!(greeted["serverInfo"]["version"], env!("CARGO_PKG_VERSION"));
    let listed = ask(&mut client, "tools/list", &json!({}))?;
    let tools: Vec<(&str, &str)> = listed["tools"]
        .as_array()
        .ok_or("no list of tools")?
        .iter()
        .filter_map(|tool| Some((tool["name"].as_str()?, tool["description"].as_str()?)))
        .collect();
    let verbs: Vec<(&str, &str)> = VERBS
        .iter()
        .filter(|verb| verb.agents)
        .map(|verb| (verb.name, verb.summary))
        .collect();
    assert_eq!(tools, verbs);
    assert_eq!(leave(client)?, (true, String::new()));
    Ok(())
}

#[test]
fn orient_fails_without_a_project_and_briefs_the_agent_once_there_is_one() -> Result<(), Box<dyn Error>> {
    let folder = fresh(BASE, "calling")?;
    let mut client = connect(&folder)?;
    greet(&mut client)?;
    let call = json!({"name": "orient", "arguments": {}});
    let refused = ask(&mut client, "tools/call", &call)?;
    assert_eq!(refused["isError"], true);
    assert!(
        refused["content"][0]["text"]
            .as_str()
            .ok_or("no text")?
            .ends_with("[missing]")
    );
    assert!(
        Command::new(env!("CARGO_BIN_EXE_hypha"))
            .arg("init")
            .current_dir(&folder)
            .output()?
            .status
            .success()
    );
    let briefed = ask(&mut client, "tools/call", &call)?;
    assert_eq!(briefed["isError"], false);
    assert!(
        briefed["content"][0]["text"]
            .as_str()
            .ok_or("no text")?
            .contains("YOU        agent a\n")
    );
    assert_eq!(leave(client)?, (true, String::new()));
    Ok(())
}

#[test]
fn a_client_that_leaves_before_greeting_fails_the_command() -> Result<(), Box<dyn Error>> {
    let (served, complained) = leave(connect(&fresh(BASE, "leaving")?)?)?;
    assert!(!served);
    assert!(complained.starts_with("error: the MCP session ended early: "));
    assert!(complained.ends_with("[protocol]\n"));
    Ok(())
}
