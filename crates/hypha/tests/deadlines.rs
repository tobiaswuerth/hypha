mod hearing;
mod listening;

use core::time::Duration;
use std::error::Error;
use std::io::{Write, pipe};
use std::net::{TcpListener, TcpStream};

use hearing::{DEADLINE, Heard};
use listening::accepted;

const SHORT: Duration = Duration::from_millis(200);

#[test]
fn a_source_that_goes_quiet_fails_at_the_deadline_with_what_it_said() -> Result<(), Box<dyn Error>> {
    let (source, mut sink) = pipe()?;
    let mut heard = Heard::new(source, SHORT);
    writeln!(sink, "first")?;
    writeln!(sink, "second")?;
    let failure = heard
        .collect("the third line", |lines| lines.iter().any(|line| line == "third"))
        .err()
        .ok_or("a quiet source did not fail")?;
    assert_eq!(
        failure.to_string(),
        "waited 0.2 seconds for the third line and heard only [\"first\", \"second\"]"
    );
    drop(sink);
    Ok(())
}

#[test]
fn a_source_that_prints_nothing_fails_with_nothing_heard() -> Result<(), Box<dyn Error>> {
    let (source, sink) = pipe()?;
    let mut heard = Heard::new(source, SHORT);
    let failure = heard.drain("the end").err().ok_or("a silent source did not fail")?;
    assert_eq!(failure.to_string(), "waited 0.2 seconds for the end and heard only []");
    drop(sink);
    Ok(())
}

#[test]
fn collect_returns_the_lines_up_to_the_wanted_one_and_keeps_the_rest_for_later() -> Result<(), Box<dyn Error>> {
    let (source, mut sink) = pipe()?;
    let mut heard = Heard::new(source, DEADLINE);
    sink.write_all(b"one\r\ntwo\nthree\n")?;
    drop(sink);
    let first = heard.collect("two", |lines| lines.iter().any(|line| line == "two"))?;
    assert_eq!(first, ["one", "two"]);
    assert_eq!(heard.drain("the rest")?, ["three"]);
    Ok(())
}

#[test]
fn text_gives_every_line_until_the_source_ends_each_with_its_newline() -> Result<(), Box<dyn Error>> {
    let (source, mut sink) = pipe()?;
    let mut heard = Heard::new(source, DEADLINE);
    sink.write_all(b"one\r\ntwo\n")?;
    drop(sink);
    assert_eq!(heard.text("the end")?, "one\ntwo\n");
    Ok(())
}

#[test]
fn a_source_that_ends_before_the_wanted_line_fails_and_says_so() -> Result<(), Box<dyn Error>> {
    let (source, mut sink) = pipe()?;
    let mut heard = Heard::new(source, DEADLINE);
    writeln!(sink, "only")?;
    drop(sink);
    let failure = heard
        .collect("another", |lines| lines.len() > 1)
        .err()
        .ok_or("an ended source did not fail")?;
    assert_eq!(failure.to_string(), "the output ended before another; heard [\"only\"]");
    Ok(())
}

#[test]
fn a_listener_nobody_connects_to_fails_at_the_deadline() -> Result<(), Box<dyn Error>> {
    let listener = TcpListener::bind(("127.0.0.1", 0))?;
    let failure = accepted(&listener, "the check", SHORT)
        .err()
        .ok_or("nobody connected, yet it did not fail")?;
    assert_eq!(
        failure.to_string(),
        "nothing connected within 0.2 seconds while waiting for the check"
    );
    Ok(())
}

#[test]
fn a_listener_hands_back_the_stream_that_connects() -> Result<(), Box<dyn Error>> {
    let listener = TcpListener::bind(("127.0.0.1", 0))?;
    let client = TcpStream::connect(listener.local_addr()?)?;
    let stream = accepted(&listener, "the client", DEADLINE)?;
    assert_eq!(stream.peer_addr()?, client.local_addr()?);
    Ok(())
}
