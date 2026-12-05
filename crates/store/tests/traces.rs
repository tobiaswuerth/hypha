use std::error::Error;
use std::fs;
use std::io::Write;

use hypha_domain::answers::Code;
use hypha_store::{MOST_TRACE_BYTES, MOST_TRACES, TRACES, Traced, create, open_trace, read_trace};
use hypha_testkit::fresh;

const LINE: usize = 100;

fn lines(count: usize) -> String {
    format!("{}\n", "x".repeat(LINE - 1)).repeat(count)
}

#[test]
fn a_trace_collects_what_a_command_writes_and_is_read_from_where_it_stopped() -> Result<(), Box<dyn Error>> {
    let site = create(&fresh!("trace")?)?;
    let mut trace = open_trace(&site, 7)?;
    assert_eq!(trace.path, site.store.with_file_name(TRACES).join("7.log"));
    trace.file.write_all(b"one\ntwo\n")?;
    let mut twin = trace.twin()?;
    twin.write_all(b"three\n")?;
    assert_eq!(
        read_trace(&site, 7, 0)?,
        Traced {
            text: "one\ntwo\nthree\n".to_owned(),
            next: 14,
            more: false
        }
    );
    assert_eq!(
        read_trace(&site, 7, 8)?,
        Traced {
            text: "three\n".to_owned(),
            next: 14,
            more: false
        }
    );
    assert_eq!(
        read_trace(&site, 7, 900)?,
        Traced {
            text: String::new(),
            next: 14,
            more: false
        }
    );
    Ok(())
}

#[test]
fn a_job_without_a_trace_reads_as_an_empty_one() -> Result<(), Box<dyn Error>> {
    let site = create(&fresh!("trace-none")?)?;
    assert_eq!(
        read_trace(&site, 3, 0)?,
        Traced {
            text: String::new(),
            next: 0,
            more: false
        }
    );
    Ok(())
}

#[test]
fn a_long_trace_comes_in_chunks_that_end_at_a_line() -> Result<(), Box<dyn Error>> {
    let site = create(&fresh!("trace-long")?)?;
    open_trace(&site, 1)?.file.write_all(lines(700).as_bytes())?;
    let first = read_trace(&site, 1, 0)?;
    assert!(first.more);
    assert_eq!(first.next, 65_500);
    assert_eq!(first.text, lines(655));
    let second = read_trace(&site, 1, first.next)?;
    assert!(!second.more);
    assert_eq!(second.next, 70_000);
    assert_eq!(second.text, lines(45));
    Ok(())
}

#[test]
fn a_chunk_without_a_line_end_is_cut_at_the_size_limit() -> Result<(), Box<dyn Error>> {
    let site = create(&fresh!("trace-flat")?)?;
    open_trace(&site, 1)?.file.write_all("y".repeat(70_000).as_bytes())?;
    let first = read_trace(&site, 1, 0)?;
    assert!(first.more);
    assert_eq!(first.next, MOST_TRACE_BYTES);
    assert_eq!(first.text.len(), 65_536);
    let second = read_trace(&site, 1, first.next)?;
    assert!(!second.more);
    assert_eq!(second.next, 70_000);
    assert_eq!(second.text.len(), 4_464);
    Ok(())
}

#[test]
fn a_trace_that_stops_inside_a_character_still_reads_as_text() -> Result<(), Box<dyn Error>> {
    let site = create(&fresh!("trace-bytes")?)?;
    open_trace(&site, 1)?.file.write_all(&[b'a', 0xff, b'\n'])?;
    let read = read_trace(&site, 1, 0)?;
    assert_eq!(read.text, "a\u{fffd}\n");
    assert_eq!(read.next, 3);
    Ok(())
}

#[test]
fn a_character_cut_off_at_the_end_of_a_read_waits_for_its_rest() -> Result<(), Box<dyn Error>> {
    let site = create(&fresh!("trace-cut")?)?;
    let mut trace = open_trace(&site, 1)?;
    trace.file.write_all(&[b'a', b'b', 0xf0, 0x9f, 0x98])?;
    let early = read_trace(&site, 1, 0)?;
    assert_eq!((early.text.as_str(), early.next, early.more), ("ab", 2, false));
    trace.file.write_all(&[0x80, b'\n'])?;
    let whole = read_trace(&site, 1, early.next)?;
    assert_eq!((whole.text.as_str(), whole.next), ("\u{1f600}\n", 7));
    Ok(())
}

#[test]
fn a_long_line_is_cut_between_characters() -> Result<(), Box<dyn Error>> {
    let site = create(&fresh!("trace-cut-long")?)?;
    let line = format!("{}\u{20ac}\n", "y".repeat(65_534));
    open_trace(&site, 1)?.file.write_all(line.as_bytes())?;
    let first = read_trace(&site, 1, 0)?;
    assert_eq!((first.next, first.more), (65_534, true));
    let second = read_trace(&site, 1, first.next)?;
    assert_eq!(first.text + &second.text, line);
    Ok(())
}

#[test]
fn opening_a_trace_starts_it_anew_and_drops_the_one_that_fell_out_of_the_window() -> Result<(), Box<dyn Error>> {
    let site = create(&fresh!("trace-window")?)?;
    let old = open_trace(&site, 1)?;
    let kept = open_trace(&site, 2)?;
    assert!(old.path.exists());
    open_trace(&site, 1 + MOST_TRACES)?;
    assert!(!old.path.exists());
    assert!(kept.path.exists());
    let again = open_trace(&site, 2)?;
    assert_eq!(fs::metadata(&again.path)?.len(), 0);
    Ok(())
}

#[test]
fn a_trace_fails_with_its_folder_when_that_cannot_be_made() -> Result<(), Box<dyn Error>> {
    let site = create(&fresh!("trace-blocked")?)?;
    let folder = site.store.with_file_name(TRACES);
    fs::write(&folder, "")?;
    let failure = open_trace(&site, 1).err().ok_or("opened a trace inside a file")?;
    assert_eq!(failure.code, Code::Storage);
    assert!(
        failure.message.starts_with(&folder.display().to_string()),
        "{}",
        failure.message
    );
    Ok(())
}

#[test]
fn a_trace_that_is_no_file_fails_with_its_path() -> Result<(), Box<dyn Error>> {
    let site = create(&fresh!("trace-folder")?)?;
    let path = site.store.with_file_name(TRACES).join("4.log");
    fs::create_dir_all(&path)?;
    let failure = read_trace(&site, 4, 0).err().ok_or("read a folder as a trace")?;
    assert_eq!(failure.code, Code::Storage);
    assert!(
        failure.message.starts_with(&path.display().to_string()),
        "{}",
        failure.message
    );
    Ok(())
}
