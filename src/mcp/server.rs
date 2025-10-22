//! MCP服务器
//!
//! 实现stdio通信的JSON-RPC 2.0服务器

use crate::config::Config;
use crate::error::{Error, Result};
use crate::mcp::handler::McpHandler;
use crate::mcp::schema::{JsonRpcRequest, JsonRpcResponse};
use crate::providers::{ChainlinkProvider, EthereumProvider, UniswapProvider};
use std::sync::Arc;
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader, BufWriter};

/// 应用状态
pub struct AppState {
    pub eth_provider: Arc<EthereumProvider>,
    pub chainlink_provider: Arc<ChainlinkProvider>,
    pub uniswap_provider: Arc<UniswapProvider>,
    pub config: Config,
}

impl AppState {
    /// 创建新的应用状态
    pub async fn new(config: Config) -> Result<Self> {
        tracing::info!("Initializing application state...");

        // 创建Ethereum Provider
        let eth_provider = EthereumProvider::new(&config.rpc_url).await?;
        let eth_provider = Arc::new(eth_provider);

        // 创建Chainlink Provider
        let chainlink_provider = ChainlinkProvider::new(
            eth_provider.client(),
            config.chainlink_feed_registry.clone(),
            config.price_cache_ttl,
            config.cache_max_capacity,
        )
        .await?;
        let chainlink_provider = Arc::new(chainlink_provider);

        // 创建Uniswap Provider
        let uniswap_provider = UniswapProvider::new(eth_provider.client())?;
        let uniswap_provider = Arc::new(uniswap_provider);

        tracing::info!("Application state initialized successfully");

        Ok(Self {
            eth_provider,
            chainlink_provider,
            uniswap_provider,
            config,
        })
    }
}

/// MCP服务器
pub struct McpServer {
    #[allow(dead_code)]
    state: Arc<AppState>,
    handler: McpHandler,
}

impl McpServer {
    /// 创建新的MCP服务器
    pub fn new(state: Arc<AppState>) -> Self {
        let handler = McpHandler::new(
            state.eth_provider.clone(),
            state.chainlink_provider.clone(),
            state.uniswap_provider.clone(),
        );

        Self { state, handler }
    }

    /// 运行服务器（主循环）
    pub async fn run(self) -> Result<()> {
        tracing::info!("Starting MCP server...");

        let stdin = tokio::io::stdin();
        let stdout = tokio::io::stdout();

        let mut reader = BufReader::new(stdin);
        let mut writer = BufWriter::new(stdout);

        let mut line_buffer = String::new();

        loop {
            line_buffer.clear();

            // 异步读取一行
            match reader.read_line(&mut line_buffer).await {
                Ok(0) => {
                    // EOF
                    tracing::info!("EOF received, shutting down");
                    break;
                }
                Ok(_) => {
                    let line = line_buffer.trim();
                    if line.is_empty() {
                        continue;
                    }

                    // 处理请求
                    let response = self.handle_request(line).await;

                    // 写入响应
                    if let Ok(response_str) = response {
                        if let Err(e) = writer.write_all(response_str.as_bytes()).await {
                            tracing::error!("Failed to write response: {}", e);
                            break;
                        }
                        if let Err(e) = writer.write_all(b"\n").await {
                            tracing::error!("Failed to write newline: {}", e);
                            break;
                        }
                        if let Err(e) = writer.flush().await {
                            tracing::error!("Failed to flush writer: {}", e);
                            break;
                        }
                    }
                }
                Err(e) => {
                    tracing::error!("Read error: {}", e);
                    break;
                }
            }
        }

        tracing::info!("MCP server stopped");
        Ok(())
    }

    /// 处理单个请求
    async fn handle_request(&self, line: &str) -> Result<String> {
        // 解析JSON-RPC请求
        let request: JsonRpcRequest = match serde_json::from_str(line) {
            Ok(req) => req,
            Err(e) => {
                tracing::error!("Failed to parse request: {}", e);
                let response = JsonRpcResponse::error(
                    None,
                    -32700,
                    format!("Parse error: {}", e),
                );
                return Ok(serde_json::to_string(&response)?);
            }
        };

        tracing::debug!("Received request: method={}", request.method);

        // 处理请求
        let response = match self.dispatch_request(&request).await {
            Ok(result) => JsonRpcResponse::success(request.id.clone(), result),
            Err(e) => {
                tracing::error!("Request error: {}", e);
                JsonRpcResponse::error(
                    request.id.clone(),
                    e.to_rpc_error_code(),
                    e.to_string(),
                )
            }
        };

        // 序列化响应
        serde_json::to_string(&response).map_err(|e| Error::Serialization(e))
    }

    /// 分发请求到对应的处理器
    async fn dispatch_request(&self, request: &JsonRpcRequest) -> Result<serde_json::Value> {
        match request.method.as_str() {
            "tools/list" => self.handler.handle_tools_list().await,
            "tools/call" => self.handler.handle_tool_call(request.params.clone()).await,
            "initialize" => self.handle_initialize().await,
            "ping" => self.handle_ping().await,
            _ => Err(Error::MethodNotFound(request.method.clone())),
        }
    }

    /// 处理initialize请求
    async fn handle_initialize(&self) -> Result<serde_json::Value> {
        Ok(serde_json::json!({
            "protocolVersion": "2024-11-05",
            "capabilities": {
                "tools": {}
            },
            "serverInfo": {
                "name": "ethereum-mcp-server",
                "version": env!("CARGO_PKG_VERSION")
            }
        }))
    }

    /// 处理ping请求
    async fn handle_ping(&self) -> Result<serde_json::Value> {
        Ok(serde_json::json!({}))
    }
}
