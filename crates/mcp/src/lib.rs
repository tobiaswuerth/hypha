use core::error::Error;

use hypha_app::{ORIENT, Setting};
use hypha_domain::answers::{Code, Failure};
use rmcp::transport::stdio;
use rmcp::{ServerHandler, ServiceExt, tool, tool_handler, tool_router};
use tokio::runtime::Builder;

#[derive(Debug, Clone)]
struct Server {
    setting: Setting,
}

#[tool_router]
impl Server {
    #[tool(description = ORIENT.summary)]
    fn orient(&self) -> Result<String, String> {
        (ORIENT.run)(&self.setting)
            .map(|briefing| briefing.to_string())
            .map_err(|failure| failure.to_string())
    }
}

#[tool_handler(
    name = "hypha",
    instructions = "Call orient first: it says where you are and what needs your attention."
)]
impl ServerHandler for Server {}

pub fn serve(setting: Setting) -> Result<(), Failure> {
    session(setting).map_err(|error| Failure {
        code: Code::Protocol,
        message: format!("the MCP session ended early: {error}"),
    })
}

fn session(setting: Setting) -> Result<(), Box<dyn Error>> {
    let runtime = Builder::new_current_thread().enable_all().build()?;
    runtime.block_on(async {
        Server { setting }.serve(stdio()).await?.waiting().await?;
        Ok(())
    })
}
