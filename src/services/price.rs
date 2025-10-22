//! 价格查询服务
//!
//! 从Chainlink预言机获取代币价格

use crate::error::{Error, Result};
use crate::providers::ChainlinkProvider;
use crate::utils::validate_token_address;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::sync::Arc;

/// 价格查询服务
pub struct PriceService {
    chainlink_provider: Arc<ChainlinkProvider>,
}

impl PriceService {
    pub fn new(chainlink_provider: Arc<ChainlinkProvider>) -> Self {
        Self { chainlink_provider }
    }

    /// 获取代币价格
    pub async fn get_price(&self, args: PriceArgs) -> Result<PriceResult> {
        // 判断输入是符号还是地址
        let price_data = if args.token.starts_with("0x") {
            // 按地址查询
            let token_address = validate_token_address(&args.token)?;
            self.chainlink_provider
                .get_price_by_address(token_address)
                .await?
        } else {
            // 按符号查询
            self.chainlink_provider
                .get_latest_price(&args.token)
                .await?
        };

        // 检查数据是否过期
        let is_stale = price_data.is_stale(3600); // 1小时
        if is_stale {
            tracing::warn!(
                "Price data for {} is stale (updated at: {})",
                args.token,
                price_data.updated_at
            );
        }

        // 转换为USD价格
        let usd_price = price_data.price();

        // 计算ETH价格（如果不是ETH本身）
        let eth_price = if args.token.to_uppercase() != "ETH" {
            Some(self.calculate_eth_price(&args.token, usd_price).await?)
        } else {
            None
        };

        let updated_at = DateTime::from_timestamp(price_data.updated_at.as_u64() as i64, 0)
            .unwrap_or_else(|| Utc::now());

        Ok(PriceResult {
            token: args.token.clone(),
            usd_price,
            eth_price,
            decimals: price_data.decimals,
            round_id: price_data.round_id,
            updated_at,
            is_stale,
        })
    }

    /// 计算ETH价格（通过USD价格换算）
    async fn calculate_eth_price(&self, _token_symbol: &str, token_usd_price: f64) -> Result<f64> {
        // 获取ETH/USD价格
        let eth_price_data = self.chainlink_provider.get_latest_price("ETH").await?;
        let eth_usd_price = eth_price_data.price();

        // 计算 token/ETH = (token/USD) / (ETH/USD)
        if eth_usd_price > 0.0 {
            Ok(token_usd_price / eth_usd_price)
        } else {
            Err(Error::internal("ETH price is zero"))
        }
    }
}

/// 价格查询参数
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct PriceArgs {
    /// 代币符号或地址
    /// 示例: "ETH", "BTC", "0xA0b86991c6218b36c1d19D4a2e9Eb0cE3606eB48"
    pub token: String,
}

/// 价格查询结果
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PriceResult {
    /// 代币符号或地址
    pub token: String,

    /// USD价格
    pub usd_price: f64,

    /// ETH价格（如果token不是ETH）
    #[serde(skip_serializing_if = "Option::is_none")]
    pub eth_price: Option<f64>,

    /// 价格小数位数
    pub decimals: u8,

    /// Chainlink轮次ID（序列化为字符串以避免JSON数字溢出）
    #[serde(serialize_with = "serialize_u128_as_string")]
    pub round_id: u128,

    /// 更新时间
    pub updated_at: DateTime<Utc>,

    /// 数据是否过期
    pub is_stale: bool,
}

/// 将 u128 序列化为字符串（避免 JSON 数字溢出）
fn serialize_u128_as_string<S>(value: &u128, serializer: S) -> std::result::Result<S::Ok, S::Error>
where
    S: serde::Serializer,
{
    serializer.serialize_str(&value.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_price_args_deserialization() {
        let json = r#"{"token": "ETH"}"#;
        let args: PriceArgs = serde_json::from_str(json).unwrap();
        assert_eq!(args.token, "ETH");
    }

    #[test]
    fn test_price_args_with_address() {
        let json = r#"{"token": "0xA0b86991c6218b36c1d19D4a2e9Eb0cE3606eB48"}"#;
        let args: PriceArgs = serde_json::from_str(json).unwrap();
        assert!(args.token.starts_with("0x"));
    }

    #[test]
    fn test_price_result_serialization_with_large_round_id() {
        // 测试大整数序列化为字符串
        let result = PriceResult {
            token: "ETH".to_string(),
            usd_price: 2450.75,
            eth_price: None,
            decimals: 8,
            round_id: 18446744073709551615u128, // 接近 u64::MAX
            updated_at: chrono::Utc::now(),
            is_stale: false,
        };

        // 序列化应该成功
        let json = serde_json::to_string(&result).unwrap();

        // round_id 应该是字符串
        assert!(json.contains("\"round_id\":\"18446744073709551615\""));
    }
}
