use std::error::Error;
use std::fs;
use std::io::{BufRead, BufReader, ErrorKind};
use std::net::{TcpListener, TcpStream};
use std::path::Path;
use std::process::{Child, Output, Stdio};

use crate::common::hypha;

pub struct Tree {
    pub work: Child,
    told: BufReader<TcpStream>,
}

#[cfg(windows)]
fn scripted(folder: &Path, port: u16) -> Result<Vec<String>, Box<dyn Error>> {
    let child = format!(
        "$client = New-Object System.Net.Sockets.TcpClient('127.0.0.1', {port})\n\
         $writer = New-Object System.IO.StreamWriter($client.GetStream())\n\
         $writer.AutoFlush = $true\n\
         $writer.WriteLine('ready')\n\
         Start-Sleep -Seconds 20\n\
         $writer.WriteLine('survived')\n"
    );
    fs::write(folder.join("child.ps1"), child)?;
    fs::write(
        folder.join("parent.ps1"),
        "& powershell -NoProfile -ExecutionPolicy Bypass -File child.ps1\n",
    )?;
    let words = [
        "powershell",
        "-NoProfile",
        "-ExecutionPolicy",
        "Bypass",
        "-File",
        "parent.ps1",
        "{file}",
    ];
    Ok(words.map(str::to_owned).to_vec())
}

#[cfg(not(windows))]
fn scripted(folder: &Path, port: u16) -> Result<Vec<String>, Box<dyn Error>> {
    let parent =
        format!("exec 3<>/dev/tcp/127.0.0.1/{port}\n( echo ready >&3; sleep 20; echo survived >&3 ) &\nwait\n");
    fs::write(folder.join("parent.sh"), parent)?;
    Ok(["bash", "parent.sh", "{file}"].map(str::to_owned).to_vec())
}

pub fn called(folder: &Path) -> Result<(TcpListener, Vec<String>), Box<dyn Error>> {
    let listener = TcpListener::bind(("127.0.0.1", 0))?;
    let words = scripted(folder, listener.local_addr()?.port())?;
    Ok((listener, words))
}

pub fn answered(listener: &TcpListener) -> Result<BufReader<TcpStream>, Box<dyn Error>> {
    let (stream, _) = listener.accept()?;
    let mut told = BufReader::new(stream);
    let mut line = String::new();
    told.read_line(&mut line)?;
    assert_eq!(line.trim_end(), "ready", "the grandchild of the command did not report");
    Ok(told)
}

pub fn left(told: &mut BufReader<TcpStream>) -> Result<Vec<String>, Box<dyn Error>> {
    let mut lines = Vec::new();
    loop {
        let mut line = String::new();
        match told.read_line(&mut line) {
            Ok(0) => return Ok(lines),
            Ok(_) => lines.push(line),
            Err(error) if matches!(error.kind(), ErrorKind::ConnectionReset | ErrorKind::ConnectionAborted) => {
                return Ok(lines);
            }
            Err(error) => return Err(error.into()),
        }
    }
}

impl Tree {
    pub fn start(folder: &Path) -> Result<Self, Box<dyn Error>> {
        let (listener, words) = called(folder)?;
        let work = hypha(folder, None)
            .args(["work", "a", "--"])
            .args(words)
            .stdout(Stdio::piped())
            .spawn()?;
        let told = answered(&listener)?;
        Ok(Self { work, told })
    }

    pub fn rest(&mut self) -> Result<Vec<String>, Box<dyn Error>> {
        left(&mut self.told)
    }

    pub fn finish(self) -> Result<Output, Box<dyn Error>> {
        Ok(self.work.wait_with_output()?)
    }
}
