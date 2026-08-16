use crate::auth::Credentials;
use crate::client::Client;
use crate::config::Config;
use crate::tools::*;
use rust_mcp_sdk::mcp_http::{
    GenericBody, GenericBodyExt, HealthHandler, McpAppState, McpHttpHandler, McpMountOptions,
    McpHttpResult, Middleware, MiddlewareNext,
};
use rust_mcp_sdk::schema::{
    schema_utils::CallToolError, CallToolRequestParams, CallToolResult, Implementation,
    InitializeResult, ListToolsResult, PaginatedRequestParams, ProtocolVersion, RpcError,
    ServerCapabilities, ServerCapabilitiesTools,
};
use rust_mcp_sdk::{
    id_generator::{FastIdGenerator, UuidGenerator},
    mcp_server::{server_runtime, McpServerOptions, ServerHandler},
    session_store::InMemorySessionStore,
    McpServer, StdioTransport, ToMcpServerHandler, TransportOptions, MCP_SESSION_ID_HEADER,
};
use std::collections::HashMap;
use std::sync::{Arc, Mutex, LazyLock};
use std::time::Duration;

static SESSION_CREDS: LazyLock<Mutex<HashMap<String, Credentials>>> =
    LazyLock::new(|| Mutex::new(HashMap::new()));

pub struct AppState {
    pub client: Client,
}

fn header_val<'a>(req: &http::Request<&'a str>, name: &str) -> Option<String> {
    req.headers()
        .get(name)
        .and_then(|v| v.to_str().ok())
        .map(|s| s.to_string())
        .filter(|s| !s.is_empty())
}

impl AppState {
    fn current_creds(&self, session_id: &Option<String>) -> Option<Credentials> {
        let map = SESSION_CREDS.lock().unwrap();
        session_id.as_ref().and_then(|sid| map.get(sid).cloned())
    }
}

#[async_trait::async_trait]
impl ServerHandler for AppState {
    async fn handle_list_tools_request(
        &self,
        _params: Option<PaginatedRequestParams>,
        _runtime: Arc<dyn rust_mcp_sdk::McpServer>,
    ) -> Result<ListToolsResult, RpcError> {
        Ok(ListToolsResult {
            tools: vec![
                GetCurrentUserTool::tool(),
                ListSpacesTool::tool(),
                GetSpaceTool::tool(),
                ListSpacePagesTool::tool(),
                GetPageTool::tool(),
                SearchTool::tool(),
                CreatePageTool::tool(),
                UpdatePageTool::tool(),
                DeletePageTool::tool(),
                DuplicatePageTool::tool(),
                MovePageTool::tool(),
                PageHistoryTool::tool(),
                ListCommentsTool::tool(),
                CreateCommentTool::tool(),
                UpdateCommentTool::tool(),
            ],
            meta: None,
            next_cursor: None,
        })
    }

    async fn handle_call_tool_request(
        &self,
        params: CallToolRequestParams,
        runtime: Arc<dyn rust_mcp_sdk::McpServer>,
    ) -> Result<CallToolResult, CallToolError> {
        let session_id = runtime.session_id().map(|s| s.to_string());
        let creds = self
            .current_creds(&session_id)
            .ok_or_else(|| CallToolError::from_message(
                "Docmost credentials missing: send X-Docmost-Email / X-Docmost-Password headers"
                    .to_string(),
            ))?;
        let args = serde_json::Value::Object(params.arguments.unwrap_or_default());
        let c = &self.client;
        macro_rules! call {
            ($t:ident) => {{
                let tool: $t = serde_json::from_value(args).map_err(CallToolError::new)?;
                tool.call_tool(c, &creds).await
            }};
        }
        match params.name.as_str() {
            "get_current_user" => call!(GetCurrentUserTool),
            "list_spaces" => call!(ListSpacesTool),
            "get_space" => call!(GetSpaceTool),
            "list_space_pages" => call!(ListSpacePagesTool),
            "get_page" => call!(GetPageTool),
            "search" => call!(SearchTool),
            "create_page" => call!(CreatePageTool),
            "update_page" => call!(UpdatePageTool),
            "delete_page" => call!(DeletePageTool),
            "duplicate_page" => call!(DuplicatePageTool),
            "move_page" => call!(MovePageTool),
            "page_history" => call!(PageHistoryTool),
            "list_comments" => call!(ListCommentsTool),
            "create_comment" => call!(CreateCommentTool),
            "update_comment" => call!(UpdateCommentTool),
            other => Err(CallToolError::unknown_tool(other.to_string())),
        }
    }
}

fn server_details() -> InitializeResult {
    InitializeResult {
        server_info: Implementation {
            name: "widiadocmost-mcp".into(),
            version: env!("CARGO_PKG_VERSION").into(),
            title: Some("Docmost MCP Server".into()),
            description: Some(
                "MCP server that exposes Docmost wiki (spaces, pages, comments) via MCP tools".into(),
            ),
            icons: vec![],
            website_url: None,
        },
        capabilities: ServerCapabilities {
            tools: Some(ServerCapabilitiesTools { list_changed: None }),
            ..Default::default()
        },
        meta: None,
        instructions: Some(
            "Use list_space_pages/get_page to read content, create_page/update_page to write. \
             Page IDs are UUIDs; space IDs accept slugs or UUIDs."
                .into(),
        ),
        protocol_version: ProtocolVersion::V2025_11_25.into(),
    }
}

pub async fn run_stdio(cfg: Config) -> Result<(), String> {
    let client = Client::new(&cfg).map_err(|e| e.to_string())?;
    let handler = AppState { client }.to_mcp_server_handler();
    let transport = StdioTransport::new(TransportOptions::default()).map_err(|e| e.to_string())?;
    let server = server_runtime::create_server(McpServerOptions {
        server_details: server_details(),
        transport,
        handler,
        task_store: None,
        client_task_store: None,
        message_observer: None,
    });
    server.start().await.map_err(|e| e.to_string())
}

struct Health;

impl HealthHandler for Health {
    fn call(&self, _req: http::Request<&str>) -> http::Response<GenericBody> {
        http::Response::builder()
            .status(200)
            .body(GenericBody::from_string("ok".to_string()))
            .unwrap()
    }
}

/// Reads Docmost credentials from the client-provided headers on each request and
/// stores them per MCP session. No credentials are stored on the server side
/// beyond the in-memory lookup for the active session.
struct CredentialMiddleware;

#[async_trait::async_trait]
impl Middleware for CredentialMiddleware {
    async fn handle<'req>(
        &self,
        req: http::Request<&'req str>,
        state: Arc<McpAppState>,
        next: MiddlewareNext<'req>,
    ) -> McpHttpResult<http::Response<GenericBody>> {
        let email = header_val(&req, "x-docmost-email");
        let password = header_val(&req, "x-docmost-password");
        if let (Some(email), Some(password)) = (email, password) {
            let creds = Credentials { email, password };
            if let Some(sid) = header_val(&req, MCP_SESSION_ID_HEADER) {
                SESSION_CREDS.lock().unwrap().insert(sid, creds);
            } else {
                SESSION_CREDS.lock().unwrap().insert(String::new(), creds);
            }
        }
        next(req, state).await
    }
}

pub async fn run_http(cfg: Config) -> Result<(), String> {
    let client = Client::new(&cfg).map_err(|e| e.to_string())?;
    let handler = AppState { client }.to_mcp_server_handler();
    let state: Arc<McpAppState> = Arc::new(McpAppState {
        session_store: Arc::new(InMemorySessionStore::new()),
        id_generator: Arc::new(UuidGenerator {}),
        stream_id_gen: Arc::new(FastIdGenerator::new(Some("s_"))),
        server_details: Arc::new(server_details()),
        handler,
        ping_interval: Duration::from_secs(12),
        transport_options: Default::default(),
        enable_json_response: false,
        event_store: None,
        task_store: None,
        client_task_store: None,
        message_observer: None,
    });

    let middlewares = vec![Arc::new(CredentialMiddleware) as Arc<dyn Middleware>];
    let http_handler = McpHttpHandler::new(None, middlewares, Some(Arc::new(Health)));
    let mount_opts = McpMountOptions {
        streamable_http_endpoint: "/mcp".into(),
        sse_endpoint: "/sse".into(),
        sse_messages_endpoint: "/messages".into(),
        health_endpoint: Some("/health".into()),
        ..Default::default()
    };

    let app = axum::Router::new().merge(rust_mcp_axum::mcp_routes(state, &mount_opts, http_handler));
    println!("widiadocmost-mcp http listening on http://{}/mcp", cfg.bind_addr);
    axum_server::bind(cfg.bind_addr.parse::<std::net::SocketAddr>().map_err(|e| e.to_string())?)
        .serve(app.into_make_service())
        .await
        .map_err(|e| e.to_string())
}
