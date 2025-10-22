//! 配置管理模块
//!
//! 从环境变量加载配置，支持.env文件

use crate::error::{Error, Result};
use std::env;
use std::time::Duration;

/// 应用配置
#[derive(Debug, Clone)]
pub struct Config {
    /// Ethereum RPC URL
    pub rpc_url: String,

    /// 私钥（用于签名交易）
    pub private_key: String,

    /// Chainlink Feed Registry地址（可选）
    pub chainlink_feed_registry: Option<String>,

    /// 日志级别
    pub log_level: String,

    /// RPC请求超时时间
    pub request_timeout: Duration,

    /// 价格缓存TTL（秒）
    pub price_cache_ttl: Duration,

    /// 缓存最大容量
    pub cache_max_capacity: u64,

    /// Anvil RPC URL（用于 swap 模拟，可选）
    /// 如果设置，swap_tokens 将使用 Anvil fork 进行模拟
    /// 例如: http://127.0.0.1:8545
    pub anvil_rpc_url: Option<String>,

    // 未来扩展：Redis配置
    // pub redis_url: Option<String>,
    // pub redis_pool_size: u32,
}

impl Config {
    /// 从环境变量加载配置
    pub fn from_env() -> Result<Self> {
        // 加载.env文件（如果存在）
        dotenv::dotenv().ok();

        let rpc_url = env::var("RPC_URL")
            .map_err(|_| Error::config("RPC_URL environment variable not set"))?;

        let private_key = env::var("PRIVATE_KEY")
            .map_err(|_| Error::config("PRIVATE_KEY environment variable not set"))?;

        // 验证私钥格式
        if !private_key.starts_with("0x") || private_key.len() != 66 {
            return Err(Error::config(
                "PRIVATE_KEY must start with 0x and be 66 characters long",
            ));
        }

        let chainlink_feed_registry = env::var("CHAINLINK_FEED_REGISTRY").ok();

        let log_level = env::var("LOG_LEVEL").unwrap_or_else(|_| "info".to_string());

        let request_timeout = env::var("REQUEST_TIMEOUT_SECS")
            .ok()
            .and_then(|s| s.parse::<u64>().ok())
            .map(Duration::from_secs)
            .unwrap_or(Duration::from_secs(10));

        let price_cache_ttl = env::var("PRICE_CACHE_TTL_SECS")
            .ok()
            .and_then(|s| s.parse::<u64>().ok())
            .map(Duration::from_secs)
            .unwrap_or(Duration::from_secs(60));

        let cache_max_capacity = env::var("CACHE_MAX_CAPACITY")
            .ok()
            .and_then(|s| s.parse::<u64>().ok())
            .unwrap_or(1000);

        let anvil_rpc_url = env::var("ANVIL_RPC_URL").ok();

        Ok(Self {
            rpc_url,
            private_key,
            chainlink_feed_registry,
            log_level,
            request_timeout,
            price_cache_ttl,
            cache_max_capacity,
            anvil_rpc_url,
        })
    }

    /// 验证配置
    pub fn validate(&self) -> Result<()> {
        if self.rpc_url.is_empty() {
            return Err(Error::config("RPC_URL cannot be empty"));
        }

        if !self.rpc_url.starts_with("http://") && !self.rpc_url.starts_with("https://") {
            return Err(Error::config("RPC_URL must start with http:// or https://"));
        }

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_private_key_validation() {
        std::env::set_var("RPC_URL", "https://eth.example.com");
        std::env::set_var("PRIVATE_KEY", "invalid_key");

        let result = Config::from_env();
        assert!(result.is_err());
    }
}
