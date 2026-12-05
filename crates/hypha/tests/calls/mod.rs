use std::error::Error;
use std::io::{ErrorKind, Read, Write};
use std::net::TcpStream;

use serde_json::Value;

use crate::hearing::DEADLINE;

pub fn exchange(port: u16, request: &str) -> Result<(u16, String), Box<dyn Error>> {
    let mut stream = TcpStream::connect(("127.0.0.1", port))?;
    stream.set_read_timeout(Some(DEADLINE))?;
    stream.write_all(request.as_bytes())?;
    let mut answer = String::new();
    if let Err(error) = stream.read_to_string(&mut answer) {
        let head = request.lines().next().unwrap_or_default();
        return Err(match error.kind() {
            ErrorKind::WouldBlock | ErrorKind::TimedOut => format!(
                "no complete answer to {head:?} on port {port} within {} seconds; heard {answer:?}",
                DEADLINE.as_secs()
            )
            .into(),
            _ => error.into(),
        });
    }
    let (head, body) = answer.split_once("\r\n\r\n").ok_or("no head")?;
    let status = head.split(' ').nth(1).ok_or("no status")?.parse()?;
    Ok((status, body.to_owned()))
}

pub fn call(port: u16, token: &str, path: &str, body: &Value) -> Result<(u16, Value), Box<dyn Error>> {
    let body = body.to_string();
    let request = format!(
        "POST {path} HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nAuthorization: Bearer {token}\r\n\
         Content-Type: application/json\r\nContent-Length: {}\r\n\r\n{body}",
        body.len()
    );
    let (status, answer) = exchange(port, &request)?;
    Ok((status, serde_json::from_str(&answer)?))
}
