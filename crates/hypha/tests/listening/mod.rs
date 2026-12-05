use core::time::Duration;
use std::error::Error;
use std::net::{TcpListener, TcpStream};
use std::sync::mpsc::channel;
use std::thread;

pub fn accepted(listener: &TcpListener, what: &str, deadline: Duration) -> Result<TcpStream, Box<dyn Error>> {
    let waiting = listener.try_clone()?;
    let (sender, connected) = channel();
    thread::spawn(move || {
        let stream = waiting
            .accept()
            .map(|(stream, _)| stream)
            .map_err(|error| error.to_string());
        sender.send(stream).ok();
    });
    match connected.recv_timeout(deadline) {
        Ok(stream) => Ok(stream?),
        Err(_) => Err(format!(
            "nothing connected within {} seconds while waiting for {what}",
            deadline.as_secs_f64()
        )
        .into()),
    }
}
