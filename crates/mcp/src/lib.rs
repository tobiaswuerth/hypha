mod json;
mod schema;
mod server;

use core::error::Error;
use core::time::Duration;

use hypha_app::{Arguments, Call, Setting, depart, renew};
use hypha_domain::answers::{Code, Failure};
use hypha_domain::ids::nickname;
use rmcp::ServiceExt;
use rmcp::transport::stdio;
use tokio::runtime::Builder;
use tokio::time::interval;

pub use json::arguments;
pub use schema::{tool, tools};

use server::Server;

pub const HEARTBEAT_SECONDS: u64 = 300;

pub fn serve(setting: Setting, clock: fn() -> i64, entropy: fn() -> u64) -> Result<(), Failure> {
    let session = entropy().max(1);
    let call = Call::new(setting, clock(), entropy(), Arguments::default()).in_session(session, &nickname(entropy()));
    let server = Server {
        call: call.clone(),
        clock,
        entropy,
    };
    let ended = session_of(server);
    let departed = depart(&call.setting, &call.actor, session, clock());
    drop(departed);
    ended.map_err(|error| Failure::new(Code::Protocol, format!("the MCP session ended early: {error}")))
}

fn session_of(server: Server) -> Result<(), Box<dyn Error>> {
    let runtime = Builder::new_current_thread().enable_all().build()?;
    runtime.block_on(async {
        tokio::spawn(heartbeat(server.call.clone(), server.clock));
        server.serve(stdio()).await?.waiting().await?;
        Ok(())
    })
}

async fn heartbeat(call: Call, clock: fn() -> i64) {
    let mut ticks = interval(Duration::from_secs(HEARTBEAT_SECONDS));
    loop {
        ticks.tick().await;
        let renewed = renew(&call.setting, &call.actor, call.session, clock());
        drop(renewed);
    }
}
