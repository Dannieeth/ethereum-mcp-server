//! Ethereum MCP Server - Main Entry Point

use clap::{Parser, ValueEnum};
use ethereum_mcp_server::{AppState, Config, HttpServer, HttpServerConfig, McpServer, Result};
use std::sync::Arc;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

/// 服务器运行模式
#[derive(Debug, Clone, ValueEnum)]
enum ServerMode {
    /// stdin/stdout 模式（MCP 标准）
    Stdio,
    /// HTTP 服务器模式
    Http,
}

/// Ethereum MCP Server
#[derive(Parser, Debug)]
#[command(
    name = "ethereum-mcp-server",
    version,
    about = "MCP server for Ethereum blockchain operations",
    long_about = None
)]
struct Args {
    /// 服务器运行模式
    #[arg(short, long, value_enum, default_value = "stdio")]
    mode: ServerMode,

    /// HTTP 服务器监听地址 (仅在 http 模式下有效)
    #[arg(long, default_value = "127.0.0.1")]
    host: String,

    /// HTTP 服务器监听端口 (仅在 http 模式下有效)
    #[arg(short, long, default_value = "3000")]
    port: u16,
}

#[tokio::main]
async fn main() -> Result<()> {
    // 解析命令行参数
    let args = Args::parse();

    // 初始化日志
    init_logging();

    // 打印启动信息
    tracing::info!("Ethereum MCP Server v{}", env!("CARGO_PKG_VERSION"));
    tracing::info!("Mode: {:?}", args.mode);

    // 加载配置
    let config = Config::from_env()?;
    config.validate()?;

    tracing::info!("Configuration loaded successfully");
    tracing::info!("RPC URL: {}", config.rpc_url);
    tracing::info!("Cache TTL: {:?}", config.price_cache_ttl);

    // 初始化应用状态
    let app_state = match AppState::new(config).await {
        Ok(state) => Arc::new(state),
        Err(e) => {
            tracing::error!("Failed to initialize app state: {}", e);
            return Err(e);
        }
    };

    // 根据模式启动不同的服务器
    match args.mode {
        ServerMode::Stdio => {
            tracing::info!("Starting in stdio mode...");
            tracing::info!("MCP server ready, waiting for requests on stdin...");

            let server = McpServer::new(app_state);
            if let Err(e) = server.run().await {
                tracing::error!("Server error: {}", e);
                return Err(e);
            }
        }
        ServerMode::Http => {
            tracing::info!("Starting in HTTP mode...");
            tracing::info!("HTTP server will listen on {}:{}", args.host, args.port);

            let http_config = HttpServerConfig {
                host: args.host,
                port: args.port,
            };

            let server = HttpServer::new(app_state, http_config);
            if let Err(e) = server.run().await {
                tracing::error!("HTTP server error: {}", e);
                return Err(e);
            }
        }
    }

    Ok(())
}

/// 初始化日志系统
fn init_logging() {
    // 从环境变量获取日志级别（默认为info）
    let env_filter = tracing_subscriber::EnvFilter::try_from_default_env()
        .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("info"));

    // 创建格式化层
    let formatting_layer = tracing_subscriber::fmt::layer()
        .with_target(true)
        .with_thread_ids(false)
        .with_file(true)
        .with_line_number(true)
        .compact();

    // 初始化订阅者
    tracing_subscriber::registry()
        .with(env_filter)
        .with(formatting_layer)
        .init();
}
