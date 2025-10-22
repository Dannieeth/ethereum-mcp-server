//! HTTP JSON-RPC 服务器
//!
//! 提供 HTTP 接口访问 MCP 服务

use crate::error::{Error, Result};
use crate::mcp::handler::McpHandler;
use crate::mcp::schema::{JsonRpcRequest, JsonRpcResponse};
use crate::mcp::AppState;
use axum::{
    extract::State,
    http::StatusCode,
    response::{IntoResponse, Response},
    routing::post,
    Json, Router,
};
use std::net::SocketAddr;
use std::sync::Arc;
use tower_http::cors::CorsLayer;
use tower_http::trace::TraceLayer;

/// HTTP 服务器配置
#[derive(Debug, Clone)]
pub struct HttpServerConfig {
    pub host: String,
    pub port: u16,
}

impl Default for HttpServerConfig {
    fn default() -> Self {
        Self {
            host: "127.0.0.1".to_string(),
            port: 3000,
        }
    }
}

/// HTTP 服务器
pub struct HttpServer {
    config: HttpServerConfig,
    handler: Arc<McpHandler>,
}

impl HttpServer {
    /// 创建新的 HTTP 服务器
    pub fn new(state: Arc<AppState>, config: HttpServerConfig) -> Self {
        let handler = Arc::new(McpHandler::new(
            state.eth_provider.clone(),
            state.chainlink_provider.clone(),
            state.uniswap_provider.clone(),
        ));

        Self { config, handler }
    }

    /// 启动 HTTP 服务器
    pub async fn run(self) -> Result<()> {
        let addr = format!("{}:{}", self.config.host, self.config.port);
        let socket_addr: SocketAddr = addr
            .parse()
            .map_err(|e| Error::config(format!("Invalid address: {}", e)))?;

        tracing::info!("Starting HTTP server on {}", addr);

        // 创建路由
        let app = Router::new()
            .route("/rpc", post(handle_rpc))
            .route("/health", axum::routing::get(handle_health))
            .layer(CorsLayer::permissive()) // 允许跨域
            .layer(TraceLayer::new_for_http()) // HTTP 请求日志
            .with_state(self.handler);

        // 启动服务器
        let listener = tokio::net::TcpListener::bind(socket_addr)
            .await
            .map_err(|e| Error::Io(e))?;

        tracing::info!("HTTP server listening on {}", addr);

        axum::serve(listener, app)
            .await
            .map_err(|e| Error::internal(format!("HTTP server error: {}", e)))
    }
}

/// 处理 JSON-RPC 请求
async fn handle_rpc(
    State(handler): State<Arc<McpHandler>>,
    Json(request): Json<JsonRpcRequest>,
) -> Response {
    tracing::debug!("Received RPC request: method={}", request.method);

    // 分发请求
    let response = match dispatch_request(&handler, &request).await {
        Ok(result) => JsonRpcResponse::success(request.id.clone(), result),
        Err(e) => {
            tracing::error!("RPC error: {}", e);
            JsonRpcResponse::error(request.id.clone(), e.to_rpc_error_code(), e.to_string())
        }
    };

    Json(response).into_response()
}

/// 分发请求到对应的处理器
async fn dispatch_request(
    handler: &McpHandler,
    request: &JsonRpcRequest,
) -> Result<serde_json::Value> {
    match request.method.as_str() {
        "tools/list" => handler.handle_tools_list().await,
        "tools/call" => handler.handle_tool_call(request.params.clone()).await,
        "initialize" => handle_initialize().await,
        "ping" => handle_ping().await,
        _ => Err(Error::MethodNotFound(request.method.clone())),
    }
}

/// 处理 initialize 请求
async fn handle_initialize() -> Result<serde_json::Value> {
    Ok(serde_json::json!({
        "protocolVersion": "2024-11-05",
        "capabilities": {
            "tools": {}
        },
        "serverInfo": {
            "name": "ethereum-mcp-server",
            "version": env!("CARGO_PKG_VERSION"),
            "transport": "http"
        }
    }))
}

/// 处理 ping 请求
async fn handle_ping() -> Result<serde_json::Value> {
    Ok(serde_json::json!({}))
}

/// 健康检查端点
async fn handle_health() -> impl IntoResponse {
    (
        StatusCode::OK,
        Json(serde_json::json!({
            "status": "healthy",
            "service": "ethereum-mcp-server",
            "version": env!("CARGO_PKG_VERSION")
        })),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_http_config_default() {
        let config = HttpServerConfig::default();
        assert_eq!(config.host, "127.0.0.1");
        assert_eq!(config.port, 3000);
    }
}
