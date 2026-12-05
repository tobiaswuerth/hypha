use std::error::Error;
use std::path::Path;
use std::process::{Child, Stdio};

use serde_json::json;

use crate::calls::call;
use crate::common::hypha;
use crate::hearing::{DEADLINE, Heard};

pub const HYPHA: &str = env!("CARGO_BIN_EXE_hypha");

pub struct View {
    pub server: Child,
    told: Heard,
    pub port: u16,
    pub token: String,
}

impl Drop for View {
    fn drop(&mut self) {
        drop(self.server.kill());
    }
}

pub fn view(mut server: Child) -> Result<View, Box<dyn Error>> {
    let mut told = Heard::new(server.stdout.take().ok_or("the server has no output")?, DEADLINE);
    let heard = told.collect("the address of the view", |lines| !lines.is_empty())?;
    let line = heard.first().ok_or("the server told no address")?;
    let address = line
        .split_whitespace()
        .find(|word| word.starts_with("http://"))
        .ok_or(format!("no address in {line:?}"))?;
    assert!(line.starts_with("hypha serve: open http://127.0.0.1:"), "{line}");
    let (origin, token) = address.split_once("/#").ok_or("no token in the address")?;
    let port = origin.rsplit_once(':').ok_or("no port")?.1.parse()?;
    Ok(View {
        server,
        told,
        port,
        token: token.to_owned(),
    })
}

pub fn serve(folder: &Path) -> Result<View, Box<dyn Error>> {
    view(
        hypha(folder, None)
            .args(["serve", "--every", "1"])
            .stdout(Stdio::piped())
            .spawn()?,
    )
}

pub fn heard_until(view: &mut View, wanted: &str) -> Result<Vec<String>, Box<dyn Error>> {
    heard_all(view, &[wanted])
}

pub fn heard_all(view: &mut View, wanted: &[&str]) -> Result<Vec<String>, Box<dyn Error>> {
    view.told.collect(&format!("{wanted:?} from the view"), |heard| {
        wanted.iter().all(|text| heard.iter().any(|line| line.contains(text)))
    })
}

pub fn quit(mut view: View) -> Result<String, Box<dyn Error>> {
    let (status, _) = call(view.port, &view.token, "/api/quit", &json!({}))?;
    assert_eq!(status, 200);
    let rest = view.told.text("the view to stop")?;
    assert!(view.server.wait()?.success());
    assert!(
        rest.ends_with(&format!("stopped the web view on port {}\n", view.port)),
        "{rest}"
    );
    Ok(rest)
}

pub fn drive(folder: &Path, command: &str, runs: &str) -> Result<(), Box<dyn Error>> {
    let set = hypha(folder, None)
        .args(["drive", "--command", command, "--runs", runs, "--start"])
        .output()?;
    assert!(set.status.success(), "{}", String::from_utf8_lossy(&set.stderr));
    Ok(())
}

pub fn driven(folder: &Path, runs: &str) -> Result<(), Box<dyn Error>> {
    drive(
        folder,
        &format!("{HYPHA} conclude --finding Settled --refs {{file}}"),
        runs,
    )
}
