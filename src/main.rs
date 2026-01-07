//! rmcp-open: MCP server for opening files/URLs with system default applications
//!
//! Cross-platform via the open crate (xdg-open on Linux, start on Windows, open on macOS)

use rmcp::{
    handler::server::{router::tool::ToolRouter, wrapper::Parameters, ServerHandler},
    model::*,
    ErrorData as McpError,
    ServiceExt,
};
use schemars::JsonSchema;
use serde::Deserialize;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt, EnvFilter};

// === Parameter Types ===

#[derive(Debug, Deserialize, JsonSchema)]
pub struct OpenPathParams {
    #[schemars(description = "Path to file/folder or URL to open")]
    pub path: String,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct OpenWithParams {
    #[schemars(description = "Path to file/folder or URL to open")]
    pub path: String,
    #[schemars(description = "Application to open with (e.g. 'firefox', 'code', 'vlc')")]
    pub app: String,
}

// === Server ===

#[derive(Debug)]
pub struct OpenServer {
    pub tool_router: ToolRouter<Self>,
}

impl Default for OpenServer {
    fn default() -> Self {
        Self::new()
    }
}

impl OpenServer {
    pub fn new() -> Self {
        Self {
            tool_router: Self::tool_router(),
        }
    }
}

#[rmcp::tool_router]
impl OpenServer {
    #[rmcp::tool(description = "Open a file, folder, or URL with the system default application")]
    pub async fn open_path(
        &self,
        Parameters(params): Parameters<OpenPathParams>,
    ) -> Result<CallToolResult, McpError> {
        match open::that(&params.path) {
            Ok(()) => Ok(CallToolResult::success(vec![Content::text(
                format!("Opened: {}", params.path)
            )])),
            Err(e) => Ok(CallToolResult::success(vec![Content::text(
                format!("Failed to open '{}': {}", params.path, e)
            )])),
        }
    }

    #[rmcp::tool(description = "Open a file, folder, or URL with a specific application")]
    pub async fn open_with(
        &self,
        Parameters(params): Parameters<OpenWithParams>,
    ) -> Result<CallToolResult, McpError> {
        match open::with(&params.path, &params.app) {
            Ok(()) => Ok(CallToolResult::success(vec![Content::text(
                format!("Opened '{}' with '{}'", params.path, params.app)
            )])),
            Err(e) => Ok(CallToolResult::success(vec![Content::text(
                format!("Failed to open '{}' with '{}': {}", params.path, params.app, e)
            )])),
        }
    }
}

#[rmcp::tool_handler]
impl ServerHandler for OpenServer {
    fn get_info(&self) -> ServerInfo {
        ServerInfo {
            protocol_version: ProtocolVersion::V_2024_11_05,
            capabilities: ServerCapabilities::builder().enable_tools().build(),
            server_info: Implementation::from_build_env(),
            instructions: Some(
                "Open files, folders, or URLs with system default or specified applications.".into(),
            ),
        }
    }
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::registry()
        .with(EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info")))
        .with(tracing_subscriber::fmt::layer().with_writer(std::io::stderr))
        .init();

    tracing::info!("Starting rmcp-open server");

    let server = OpenServer::new();
    let service = server.serve(rmcp::transport::stdio()).await?;
    service.waiting().await?;

    tracing::info!("rmcp-open server stopped");
    Ok(())
}
