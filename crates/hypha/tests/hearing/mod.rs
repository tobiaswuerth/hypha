use core::time::Duration;
use std::error::Error;
use std::io::{BufRead, BufReader, ErrorKind, Read};
use std::sync::mpsc::{Receiver, RecvTimeoutError, channel};
use std::thread;

pub const DEADLINE: Duration = Duration::from_secs(120);

type Line = Result<String, String>;

pub struct Heard {
    lines: Receiver<Line>,
    said: Vec<String>,
    deadline: Duration,
}

fn read_lines(source: impl Read, send: impl Fn(Line) -> bool) {
    let mut reader = BufReader::new(source);
    loop {
        let mut line = String::new();
        let delivered = match reader.read_line(&mut line) {
            Ok(0) => return,
            Ok(_) => send(Ok(line.trim_end_matches(['\r', '\n']).to_owned())),
            Err(error) if matches!(error.kind(), ErrorKind::ConnectionReset | ErrorKind::ConnectionAborted) => {
                return;
            }
            Err(error) => {
                send(Err(error.to_string()));
                return;
            }
        };
        if !delivered {
            return;
        }
    }
}

impl Heard {
    pub fn new(source: impl Read + Send + 'static, deadline: Duration) -> Self {
        let (sender, lines) = channel();
        thread::spawn(move || read_lines(source, |line| sender.send(line).is_ok()));
        Self {
            lines,
            said: Vec::new(),
            deadline,
        }
    }

    pub fn collect(&mut self, what: &str, done: impl Fn(&[String]) -> bool) -> Result<Vec<String>, Box<dyn Error>> {
        let heard = self.listen(what, &done)?;
        if done(&heard) {
            Ok(heard)
        } else {
            Err(format!("the output ended before {what}; heard {:?}", self.said).into())
        }
    }

    pub fn drain(&mut self, what: &str) -> Result<Vec<String>, Box<dyn Error>> {
        self.listen(what, &|_| false)
    }

    pub fn text(&mut self, what: &str) -> Result<String, Box<dyn Error>> {
        let lines = self.drain(what)?;
        Ok(lines.iter().flat_map(|line| [line.as_str(), "\n"]).collect())
    }

    fn listen(&mut self, what: &str, done: &dyn Fn(&[String]) -> bool) -> Result<Vec<String>, Box<dyn Error>> {
        let mut heard = Vec::new();
        while !done(&heard) {
            match self.lines.recv_timeout(self.deadline) {
                Ok(line) => {
                    let line = line.map_err(|error| format!("reading failed while waiting for {what}: {error}"))?;
                    self.said.push(line.clone());
                    heard.push(line);
                }
                Err(RecvTimeoutError::Disconnected) => break,
                Err(RecvTimeoutError::Timeout) => {
                    return Err(format!(
                        "waited {} seconds for {what} and heard only {:?}",
                        self.deadline.as_secs_f64(),
                        self.said
                    )
                    .into());
                }
            }
        }
        Ok(heard)
    }
}
