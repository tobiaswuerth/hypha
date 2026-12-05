use core::fmt::Display;
use core::future::pending;
use core::time::Duration;
use std::path::PathBuf;
use std::sync::Arc;

use hypha_app::{Census, Spawned};
use hypha_domain::answers::{Code, Failure};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};
use tokio::runtime::{Builder, Runtime};
use tokio::sync::Notify;
use tokio::time::{Interval, interval, timeout};

use crate::http::{Asked, Reply, parse};
use crate::routes::{Door, LOOPBACK, respond};

pub const PATIENCE_SECONDS: u64 = 10;
pub const CHUNK: usize = 8_192;
pub const LEAST_PULSE: Duration = Duration::from_millis(1);

pub struct Pulse {
    pub every: Duration,
    pub beat: Box<dyn FnMut()>,
}

#[derive(Debug)]
pub struct Web {
    runtime: Runtime,
    listener: TcpListener,
    door: Door,
}

pub fn open(
    directory: PathBuf,
    registry: PathBuf,
    port: u16,
    clock: fn() -> i64,
    entropy: fn() -> u64,
    listing: fn() -> Vec<Spawned>,
) -> Result<Web, Failure> {
    let runtime = Builder::new_current_thread()
        .enable_all()
        .build()
        .map_err(unbound(port))?;
    let listener = runtime
        .block_on(TcpListener::bind((LOOPBACK, port)))
        .map_err(unbound(port))?;
    let port = listener.local_addr().map_err(unbound(port))?.port();
    let token = format!("{:016x}{:016x}", entropy(), entropy());
    let door = Door {
        directory,
        registry,
        port,
        token,
        beat: 0,
        clock,
        entropy,
        census: Census::default(),
        listing,
    };
    Ok(Web {
        runtime,
        listener,
        door,
    })
}

impl Web {
    #[must_use]
    pub fn address(&self) -> String {
        format!("http://{LOOPBACK}:{}/#{}", self.door.port, self.door.token)
    }

    pub fn serve(self) -> Result<String, Failure> {
        self.run(None)
    }

    pub fn pulsed(self, pulse: Pulse) -> Result<String, Failure> {
        self.run(Some(pulse))
    }

    fn run(self, pulse: Option<Pulse>) -> Result<String, Failure> {
        let Self {
            runtime,
            listener,
            door,
        } = self;
        let door = Door {
            beat: pulse.as_ref().map_or(0, |pulse| pulse.every.as_secs()),
            ..door
        };
        runtime.block_on(accept(listener, Arc::new(door), pulse))
    }
}

async fn accept(listener: TcpListener, door: Arc<Door>, mut pulse: Option<Pulse>) -> Result<String, Failure> {
    let stop = Arc::new(Notify::new());
    let every = pulse.as_ref().map_or(LEAST_PULSE, |pulse| pulse.every.max(LEAST_PULSE));
    let mut ticker = interval(every);
    loop {
        tokio::select! {
            () = stop.notified() => return Ok(format!("stopped the web view on port {}\n", door.port)),
            () = due(&mut ticker, pulse.as_mut()) => {}
            accepted = listener.accept() => {
                let (stream, _) = accepted.map_err(unbound(door.port))?;
                tokio::spawn(answer(stream, Arc::clone(&door), Arc::clone(&stop)));
            }
        }
    }
}

async fn due(ticker: &mut Interval, pulse: Option<&mut Pulse>) {
    match pulse {
        Some(pulse) => {
            ticker.tick().await;
            (pulse.beat)();
        }
        None => pending().await,
    }
}

async fn answer(mut stream: TcpStream, door: Arc<Door>, stop: Arc<Notify>) {
    let patience = Duration::from_secs(PATIENCE_SECONDS);
    let asked = timeout(patience, request(&mut stream)).await.unwrap_or(Err(late()));
    let reply = match asked {
        Ok(asked) => respond(&asked, &door),
        Err(reply) => reply,
    };
    let written = stream.write_all(&reply.bytes()).await;
    drop(written);
    drop(stream.shutdown().await);
    if reply.stop {
        stop.notify_one();
    }
}

async fn request(stream: &mut TcpStream) -> Result<Asked, Reply> {
    let mut bytes = Vec::new();
    let mut chunk = [0_u8; CHUNK];
    loop {
        let read = stream.read(&mut chunk).await.unwrap_or_default();
        bytes.extend_from_slice(chunk.get(..read).unwrap_or_default());
        if let Some(parsed) = parse(&bytes, read == 0) {
            return parsed;
        }
    }
}

fn late() -> Reply {
    let message = format!("send the whole request within {PATIENCE_SECONDS} s");
    Reply::refused(408, "Request Timeout", &message)
}

fn unbound<E: Display>(port: u16) -> impl Fn(E) -> Failure {
    move |error| {
        let message = format!(
            "the web view cannot listen on {LOOPBACK}:{port}: {error}: pass another --port, or 0 for any free one"
        );
        Failure::new(Code::Protocol, message)
    }
}
