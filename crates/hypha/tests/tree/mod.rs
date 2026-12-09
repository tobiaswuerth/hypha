use std::error::Error;
use std::fs;
use std::net::TcpListener;
use std::path::Path;
use std::process::{Child, Stdio};

use crate::common::hypha;
use crate::hearing::{DEADLINE, Heard};
use crate::listening::accepted;

pub struct Tree {
    pub work: Child,
    told: Heard,
    out: Heard,
}

#[cfg(windows)]
fn scripted(folder: &Path, port: u16, waits: bool) -> Result<Vec<String>, Box<dyn Error>> {
    let child = format!(
        "$client = New-Object System.Net.Sockets.TcpClient('127.0.0.1', {port})\n\
         $writer = New-Object System.IO.StreamWriter($client.GetStream())\n\
         $writer.AutoFlush = $true\n\
         $writer.WriteLine('ready')\n\
         Set-Content -Path ready.txt -Value ready\n\
         Start-Sleep -Seconds 20\n\
         $writer.WriteLine('survived')\n"
    );
    fs::write(folder.join("child.ps1"), child)?;
    let parent = if waits {
        "& powershell -NoProfile -ExecutionPolicy Bypass -File child.ps1\n"
    } else {
        "Start-Process powershell -WindowStyle Hidden -ArgumentList '-NoProfile','-ExecutionPolicy','Bypass','-File','child.ps1'\n\
         while (-not (Test-Path ready.txt)) { Start-Sleep -Milliseconds 50 }\n"
    };
    fs::write(folder.join("parent.ps1"), parent)?;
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
fn scripted(folder: &Path, port: u16, waits: bool) -> Result<Vec<String>, Box<dyn Error>> {
    let end = if waits {
        "wait"
    } else {
        "while [ ! -e ready.txt ]; do sleep 0.05; done"
    };
    let parent = format!(
        "exec 3<>/dev/tcp/127.0.0.1/{port}\n( echo ready >&3; touch ready.txt; sleep 20; echo survived >&3 ) &\n{end}\n"
    );
    fs::write(folder.join("parent.sh"), parent)?;
    Ok(["bash", "parent.sh", "{file}"].map(str::to_owned).to_vec())
}

pub fn called(folder: &Path, waits: bool) -> Result<(TcpListener, Vec<String>), Box<dyn Error>> {
    let listener = TcpListener::bind(("127.0.0.1", 0))?;
    let words = scripted(folder, listener.local_addr()?.port(), waits)?;
    Ok((listener, words))
}

pub fn answered(listener: &TcpListener) -> Result<Heard, Box<dyn Error>> {
    let stream = accepted(listener, "the grandchild of the command to connect", DEADLINE)?;
    let mut told = Heard::new(stream, DEADLINE);
    let heard = told.collect("the grandchild of the command to report", |lines| !lines.is_empty())?;
    assert_eq!(heard, ["ready"], "the grandchild of the command did not report");
    Ok(told)
}

pub fn left(told: &mut Heard) -> Result<Vec<String>, Box<dyn Error>> {
    told.drain("the grandchild of the command to end")
}

impl Tree {
    pub fn start(folder: &Path, waits: bool) -> Result<Self, Box<dyn Error>> {
        let (listener, words) = called(folder, waits)?;
        let mut work = hypha(folder, None)
            .args(["work", "a", "--"])
            .args(words)
            .stdout(Stdio::piped())
            .spawn()?;
        let out = Heard::new(work.stdout.take().ok_or("the work has no output")?, DEADLINE);
        let told = answered(&listener)?;
        Ok(Self { work, told, out })
    }

    pub fn rest(&mut self) -> Result<Vec<String>, Box<dyn Error>> {
        left(&mut self.told)
    }

    pub fn finish(mut self) -> Result<(bool, String), Box<dyn Error>> {
        let told = self.out.text("the work to end")?;
        Ok((self.work.wait()?.success(), told))
    }
}
