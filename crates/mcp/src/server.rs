use core::future::{Future, ready};

use hypha_app::{BRIEFED, Call, INSTRUCTIONS, Verb, perform};
use hypha_domain::answers::{Code, Failure};
use rmcp::model::{
    CallToolRequestParams, CallToolResponse, CallToolResult, ContentBlock, Implementation, ListToolsResult,
    PaginatedRequestParams, ServerCapabilities, ServerConfig,
};
use rmcp::service::{MaybeSendFuture, RequestContext};
use rmcp::{ErrorData, RoleServer, ServerHandler};

use crate::json::arguments;
use crate::schema::{offered, tools};

#[derive(Debug, Clone)]
pub struct Server {
    pub call: Call,
    pub allowed: Option<Vec<String>>,
    pub clock: fn() -> i64,
    pub entropy: fn() -> u64,
}

impl Server {
    fn answer(&self, request: CallToolRequestParams) -> CallToolResult {
        match self.outcome(request) {
            Ok(text) => CallToolResult::success(vec![ContentBlock::text(text)]),
            Err(failure) => CallToolResult::error(vec![ContentBlock::text(format!("error: {failure}"))]),
        }
    }

    fn outcome(&self, request: CallToolRequestParams) -> Result<String, Failure> {
        let verb = tool(&request.name, self.allowed.as_deref())?;
        let arguments = arguments(&request.arguments.unwrap_or_default())?;
        let call = Call {
            now: (self.clock)(),
            entropy: (self.entropy)(),
            arguments,
            ..self.call.clone()
        };
        perform(verb, &call)
    }
}

fn tool(name: &str, allowed: Option<&[String]>) -> Result<&'static Verb, Failure> {
    let agents = offered(allowed);
    let found = agents.iter().copied().find(|verb| verb.name == name);
    found.ok_or_else(|| {
        let names: Vec<&str> = agents.iter().map(|verb| verb.name).collect();
        let message = format!("no tool {name}: call one of {}", names.join(", "));
        Failure::new(Code::Argument, message)
    })
}

impl ServerHandler for Server {
    fn get_info(&self) -> ServerConfig {
        let capabilities = ServerCapabilities::builder().enable_tools().build();
        ServerConfig::new(capabilities)
            .with_server_info(Implementation::new("hypha", env!("CARGO_PKG_VERSION")))
            .with_instructions(if self.allowed.is_some() { BRIEFED } else { INSTRUCTIONS })
    }

    fn list_tools(
        &self,
        _request: Option<PaginatedRequestParams>,
        _context: RequestContext<RoleServer>,
    ) -> impl Future<Output = Result<ListToolsResult, ErrorData>> + MaybeSendFuture + '_ {
        ready(Ok(ListToolsResult::with_all_items(tools(self.allowed.as_deref()))))
    }

    fn call_tool(
        &self,
        request: CallToolRequestParams,
        _context: RequestContext<RoleServer>,
    ) -> impl Future<Output = Result<CallToolResponse, ErrorData>> + MaybeSendFuture + '_ {
        ready(Ok(self.answer(request).into()))
    }
}
