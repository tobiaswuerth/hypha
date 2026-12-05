use std::error::Error;
use std::io::Write;
use std::path::Path;
use std::process::{Child, ChildStdin, Stdio};

use serde_json::{Value, json};

use crate::common::{hypha, said};
use crate::hearing::{DEADLINE, Heard};

pub const TEXT: &str = "/content/0/text";

pub struct Client {
    pub server: Child,
    pub requests: ChildStdin,
    pub answers: Heard,
    pub complaints: Heard,
    pub asked: u64,
}

pub fn connect_as(folder: &Path, agent: Option<&str>, role: Option<&str>) -> Result<Client, Box<dyn Error>> {
    let mut command = hypha(folder, agent);
    if let Some(name) = role {
        command.env("HYPHA_ROLE", name);
    }
    let mut server = command
        .arg("mcp")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()?;
    let requests = server.stdin.take().ok_or("the server has no input")?;
    let answers = Heard::new(server.stdout.take().ok_or("the server has no output")?, DEADLINE);
    let complaints = Heard::new(server.stderr.take().ok_or("the server has no error output")?, DEADLINE);
    Ok(Client {
        server,
        requests,
        answers,
        complaints,
        asked: 0,
    })
}

pub fn ask(client: &mut Client, method: &str, params: &Value) -> Result<Value, Box<dyn Error>> {
    client.asked += 1;
    writeln!(
        client.requests,
        "{}",
        json!({"jsonrpc": "2.0", "id": client.asked, "method": method, "params": params})
    )?;
    loop {
        let heard = client
            .answers
            .collect(&format!("the answer to request {}", client.asked), |lines| {
                !lines.is_empty()
            })?;
        let line = heard.first().ok_or("the server hung up")?;
        let answer: Value = serde_json::from_str(line)?;
        if answer.get("id").and_then(Value::as_u64) == Some(client.asked) {
            let result = answer.get("result").ok_or_else(|| format!("no result in {answer}"))?;
            return Ok(result.clone());
        }
    }
}

pub fn text<'value>(value: &'value Value, pointer: &str) -> Option<&'value str> {
    value.pointer(pointer).and_then(Value::as_str)
}

pub fn greet(client: &mut Client) -> Result<Value, Box<dyn Error>> {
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

pub fn call(client: &mut Client, name: &str, arguments: &Value) -> Result<(bool, String), Box<dyn Error>> {
    let answered = ask(client, "tools/call", &json!({"name": name, "arguments": arguments}))?;
    let failed = answered.get("isError").and_then(Value::as_bool).ok_or("no isError")?;
    Ok((failed, text(&answered, TEXT).ok_or("no text")?.to_owned()))
}

pub fn leave(mut client: Client) -> Result<(bool, String), Box<dyn Error>> {
    drop(client.requests);
    client.answers.text("the server to stop answering")?;
    let complaints = client.complaints.text("the server to stop complaining")?;
    Ok((client.server.wait()?.success(), complaints))
}

pub fn init(folder: &Path) -> Result<bool, Box<dyn Error>> {
    let (created, _, _) = said(&hypha(folder, None).arg("init").output()?);
    Ok(created)
}
