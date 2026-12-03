use serde_json::{Value, json};

pub const MOST_BYTES: usize = 65_536;
pub const HEAD_END: &[u8] = b"\r\n\r\n";
pub const JSON: &str = "application/json; charset=utf-8";
pub const GUARDS: &str = "Connection: close\r\nCache-Control: no-store\r\nX-Content-Type-Options: nosniff\r\n\
                          Referrer-Policy: no-referrer\r\nContent-Security-Policy: default-src 'self'; \
                          frame-ancestors 'none'\r\n";

#[derive(Debug, Clone, PartialEq)]
pub struct Asked {
    pub method: String,
    pub path: String,
    pub host: Option<String>,
    pub token: Option<String>,
    pub body: Option<Value>,
}

impl Asked {
    #[must_use]
    pub fn new(method: &str, path: &str) -> Self {
        Self {
            method: method.to_owned(),
            path: path.to_owned(),
            host: None,
            token: None,
            body: None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Reply {
    pub status: u16,
    pub reason: &'static str,
    pub kind: &'static str,
    pub body: String,
    pub stop: bool,
}

impl Reply {
    #[must_use]
    pub fn new(status: u16, reason: &'static str, kind: &'static str, body: String) -> Self {
        Self {
            status,
            reason,
            kind,
            body,
            stop: false,
        }
    }

    #[must_use]
    pub fn json(value: &Value) -> Self {
        Self::new(200, "OK", JSON, value.to_string())
    }

    #[must_use]
    pub fn refused(status: u16, reason: &'static str, message: &str) -> Self {
        Self::new(status, reason, JSON, json!({ "error": message }).to_string())
    }

    #[must_use]
    pub fn bytes(&self) -> Vec<u8> {
        let head = format!(
            "HTTP/1.1 {} {}\r\nContent-Type: {}\r\nContent-Length: {}\r\n{GUARDS}\r\n",
            self.status,
            self.reason,
            self.kind,
            self.body.len()
        );
        [head.as_bytes(), self.body.as_bytes()].concat()
    }
}

#[must_use]
pub fn parse(bytes: &[u8], ended: bool) -> Option<Result<Asked, Reply>> {
    let Some(at) = bytes.windows(HEAD_END.len()).position(|window| window == HEAD_END) else {
        return (ended || bytes.len() > MOST_BYTES).then(malformed);
    };
    let head = String::from_utf8_lossy(bytes.get(..at).unwrap_or_default());
    let body = bytes.get(at + HEAD_END.len()..).unwrap_or_default();
    let (mut asked, length) = match read_head(&head) {
        Ok(read) => read,
        Err(reply) => return Some(Err(reply)),
    };
    if length > MOST_BYTES {
        let message = format!("send a body of at most {MOST_BYTES} bytes");
        return Some(Err(Reply::refused(413, "Content Too Large", &message)));
    }
    if body.len() < length {
        return ended.then(malformed);
    }
    asked.body = serde_json::from_slice(body.get(..length).unwrap_or_default()).ok();
    Some(Ok(asked))
}

fn read_head(head: &str) -> Result<(Asked, usize), Reply> {
    let mut lines = head.split("\r\n");
    let mut words = lines.next().unwrap_or_default().split(' ');
    let (Some(method), Some(path), Some(version), None) = (words.next(), words.next(), words.next(), words.next())
    else {
        return Err(bad());
    };
    if !version.starts_with("HTTP/1.") {
        return Err(bad());
    }
    let mut asked = Asked::new(method, path);
    let mut length = 0;
    for line in lines {
        let (name, value) = line.split_once(':').ok_or_else(bad)?;
        let value = value.trim();
        match name.trim().to_ascii_lowercase().as_str() {
            "host" => asked.host = Some(value.to_owned()),
            "authorization" => asked.token = Some(value.to_owned()),
            "content-length" => length = value.parse().map_err(|_| bad())?,
            "transfer-encoding" => return Err(bad()),
            _ => {}
        }
    }
    Ok((asked, length))
}

fn malformed() -> Result<Asked, Reply> {
    Err(bad())
}

fn bad() -> Reply {
    Reply::refused(
        400,
        "Bad Request",
        "send one HTTP/1.1 request, its body with Content-Length",
    )
}
