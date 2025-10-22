//! 统一错误处理模块
//!
//! 定义整个应用的错误类型，使用thiserror简化错误定义

use ethers::providers::ProviderError;

/// 应用统一错误类型
#[derive(Debug, thiserror::Error)]
pub enum Error {
    /// Ethereum RPC 错误
    #[error("RPC error: {0}")]
    Rpc(#[from] ProviderError),

    /// 合约调用错误
    #[error("Contract error: {0}")]
    Contract(String),

    /// 配置错误
    #[error("Configuration error: {0}")]
    Config(String),

    /// 解析错误
    #[error("Parse error: {0}")]
    Parse(String),

    /// 序列化/反序列化错误
    #[error("Serialization error: {0}")]
    Serialization(#[from] serde_json::Error),

    /// IO 错误
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),

    /// Chainlink价格数据源未找到
    #[error("Chainlink price feed not found for token: {0}")]
    PriceFeedNotFound(String),

    /// 代币地址无效
    #[error("Invalid token address: {0}")]
    InvalidTokenAddress(String),

    /// 钱包地址无效
    #[error("Invalid wallet address: {0}")]
    InvalidWalletAddress(String),

    /// 余额不足
    #[error("Insufficient balance: required {required}, available {available}")]
    InsufficientBalance { required: String, available: String },

    /// Uniswap池未找到
    #[error("Uniswap pool not found for pair: {0} / {1}")]
    PoolNotFound(String, String),

    /// 滑点超出容忍度
    #[error("Slippage exceeded: expected {expected}, got {actual}")]
    SlippageExceeded { expected: String, actual: String },

    /// MCP协议错误
    #[error("MCP protocol error: {0}")]
    McpProtocol(String),

    /// 方法未找到
    #[error("Method not found: {0}")]
    MethodNotFound(String),

    /// 工具未找到
    #[error("Tool not found: {0}")]
    ToolNotFound(String),

    /// 参数无效
    #[error("Invalid parameters: {0}")]
    InvalidParams(String),

    /// 超时错误
    #[error("Request timeout")]
    Timeout,

    /// 其他错误
    #[error("Internal error: {0}")]
    Internal(String),
}

/// Result类型别名
pub type Result<T> = std::result::Result<T, Error>;

impl Error {
    /// 创建配置错误
    pub fn config(msg: impl Into<String>) -> Self {
        Error::Config(msg.into())
    }

    /// 创建解析错误
    pub fn parse(msg: impl Into<String>) -> Self {
        Error::Parse(msg.into())
    }

    /// 创建合约错误
    pub fn contract(msg: impl Into<String>) -> Self {
        Error::Contract(msg.into())
    }

    /// 创建内部错误
    pub fn internal(msg: impl Into<String>) -> Self {
        Error::Internal(msg.into())
    }

    /// 创建MCP协议错误
    pub fn mcp_protocol(msg: impl Into<String>) -> Self {
        Error::McpProtocol(msg.into())
    }

    /// 创建参数无效错误
    pub fn invalid_params(msg: impl Into<String>) -> Self {
        Error::InvalidParams(msg.into())
    }
}

/// 转换为JSON-RPC错误码
impl Error {
    pub fn to_rpc_error_code(&self) -> i32 {
        match self {
            Error::MethodNotFound(_) => -32601,
            Error::InvalidParams(_) => -32602,
            Error::Internal(_) => -32603,
            Error::Timeout => -32000,
            _ => -32603, // Internal error
        }
    }
}
