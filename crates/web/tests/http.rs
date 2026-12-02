use std::error::Error;

use hypha_web::{Asked, GUARDS, JSON, MOST_BYTES, Reply, parse};
use serde_json::json;

fn asked(bytes: &[u8]) -> Result<Asked, Box<dyn Error>> {
    match parse(bytes, false) {
        Some(Ok(asked)) => Ok(asked),
        other => Err(format!("not read: {other:?}").into()),
    }
}

fn refused(bytes: &[u8], ended: bool) -> Result<u16, Box<dyn Error>> {
    match parse(bytes, ended) {
        Some(Err(reply)) => Ok(reply.status),
        other => Err(format!("not refused: {other:?}").into()),
    }
}

#[test]
fn a_whole_request_is_read_with_its_headers_and_its_json_body() -> Result<(), Box<dyn Error>> {
    let body = r#"{"folder": "/home/me/shop"}"#;
    let request = format!(
        "POST /api/look HTTP/1.1\r\nHost: 127.0.0.1:4000\r\nauthorization: Bearer abc\r\n\
         Content-Type: application/json\r\nContent-Length: {}\r\n\r\n{body}",
        body.len()
    );
    let expected = Asked {
        host: Some("127.0.0.1:4000".to_owned()),
        token: Some("Bearer abc".to_owned()),
        body: Some(json!({ "folder": "/home/me/shop" })),
        ..Asked::new("POST", "/api/look")
    };
    assert_eq!(asked(request.as_bytes())?, expected);
    Ok(())
}

#[test]
fn a_request_without_a_body_or_with_one_that_is_no_json_has_none() -> Result<(), Box<dyn Error>> {
    let page = asked(b"GET /app.js HTTP/1.1\r\nHost: localhost:4000\r\n\r\n")?;
    assert_eq!(
        (page.method.as_str(), page.path.as_str(), page.body),
        ("GET", "/app.js", None)
    );
    let garbled = asked(b"POST /api/look HTTP/1.1\r\nContent-Length: 3\r\n\r\nabc")?;
    assert_eq!(garbled.body, None);
    Ok(())
}

#[test]
fn a_part_of_a_request_waits_for_the_rest_unless_the_client_ended() -> Result<(), Box<dyn Error>> {
    let head = b"GET / HTTP/1.1\r\nHost: localhost:4000";
    assert_eq!(parse(head, false), None);
    assert_eq!(refused(head, true)?, 400);
    let body = b"POST /api/look HTTP/1.1\r\nContent-Length: 10\r\n\r\n{\"a\"";
    assert_eq!(parse(body, false), None);
    assert_eq!(refused(body, true)?, 400);
    Ok(())
}

#[test]
fn a_malformed_head_is_refused() -> Result<(), Box<dyn Error>> {
    let heads = [
        "GET /\r\n\r\n",
        "GET / HTTP/1.1 more\r\n\r\n",
        "GET / SPDY/3\r\n\r\n",
        "GET / HTTP/1.1\r\nno colon here\r\n\r\n",
        "POST / HTTP/1.1\r\nContent-Length: many\r\n\r\n",
        "POST / HTTP/1.1\r\nTransfer-Encoding: chunked\r\n\r\n",
    ];
    for head in heads {
        assert_eq!(refused(head.as_bytes(), false)?, 400, "{head:?}");
    }
    Ok(())
}

#[test]
fn a_body_or_a_head_beyond_the_limit_is_refused() -> Result<(), Box<dyn Error>> {
    let large = format!("POST / HTTP/1.1\r\nContent-Length: {}\r\n\r\n", MOST_BYTES + 1);
    assert_eq!(refused(large.as_bytes(), false)?, 413);
    let endless = vec![b'a'; MOST_BYTES + 1];
    assert_eq!(refused(&endless, false)?, 400);
    Ok(())
}

#[test]
fn a_reply_is_written_with_its_length_and_the_guards() -> Result<(), Box<dyn Error>> {
    let reply = Reply::json(&json!({ "a": 1 }));
    let written = String::from_utf8(reply.bytes())?;
    let expected = format!("HTTP/1.1 200 OK\r\nContent-Type: {JSON}\r\nContent-Length: 7\r\n{GUARDS}\r\n{{\"a\":1}}");
    assert_eq!(written, expected);
    assert!(!reply.stop);
    let refusal = Reply::refused(404, "Not Found", "no page");
    assert_eq!((refusal.status, refusal.body.as_str()), (404, r#"{"error":"no page"}"#));
    assert!(GUARDS.contains("Connection: close\r\n") && GUARDS.contains("default-src 'self'"));
    Ok(())
}
