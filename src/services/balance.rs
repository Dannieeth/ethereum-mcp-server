//! 余额查询服务

use crate::error::Result;
use crate::providers::EthereumProvider;
use crate::utils::{format_balance, u256_to_decimal, validate_address, validate_token_address};
use ethers::types::Address;
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use std::sync::Arc;

/// 余额查询服务
pub struct BalanceService {
    eth_provider: Arc<EthereumProvider>,
}

impl BalanceService {
    pub fn new(eth_provider: Arc<EthereumProvider>) -> Self {
        Self { eth_provider }
    }

    /// 查询余额
    pub async fn get_balance(&self, args: BalanceArgs) -> Result<BalanceResult> {
        let wallet_address = validate_address(&args.wallet_address)?;

        // 如果提供了token地址，查询ERC20余额
        if let Some(token_addr_str) = args.token_address {
            self.get_token_balance(wallet_address, &token_addr_str)
                .await
        } else {
            // 否则查询ETH余额
            self.get_eth_balance(wallet_address).await
        }
    }

    /// 获取ETH余额
    async fn get_eth_balance(&self, wallet_address: Address) -> Result<BalanceResult> {
        let balance = self.eth_provider.get_eth_balance(wallet_address).await?;

        Ok(BalanceResult {
            wallet_address: format!("{:?}", wallet_address),
            token_address: None,
            token_symbol: "ETH".to_string(),
            token_name: "Ethereum".to_string(),
            decimals: 18,
            balance: balance.to_string(),
            balance_formatted: format_balance(balance, 18, "ETH"),
            balance_decimal: u256_to_decimal(balance, 18),
        })
    }

    /// 获取ERC20代币余额
    async fn get_token_balance(
        &self,
        wallet_address: Address,
        token_addr_str: &str,
    ) -> Result<BalanceResult> {
        let token_address = validate_token_address(token_addr_str)?;

        // 并发获取余额和代币信息
        let (balance, token_info) = tokio::try_join!(
            self.eth_provider
                .get_token_balance(token_address, wallet_address),
            self.eth_provider.get_token_info(token_address)
        )?;

        Ok(BalanceResult {
            wallet_address: format!("{:?}", wallet_address),
            token_address: Some(format!("{:?}", token_address)),
            token_symbol: token_info.symbol.clone(),
            token_name: token_info.name.clone(),
            decimals: token_info.decimals,
            balance: balance.to_string(),
            balance_formatted: format_balance(
                balance,
                token_info.decimals,
                &token_info.symbol,
            ),
            balance_decimal: u256_to_decimal(balance, token_info.decimals),
        })
    }
}

/// 余额查询参数
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct BalanceArgs {
    /// 钱包地址
    pub wallet_address: String,

    /// 可选：代币合约地址（如果不提供则查询ETH余额）
    #[serde(skip_serializing_if = "Option::is_none")]
    pub token_address: Option<String>,
}

/// 余额查询结果
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BalanceResult {
    /// 钱包地址
    pub wallet_address: String,

    /// 代币地址（如果是ETH则为None）
    #[serde(skip_serializing_if = "Option::is_none")]
    pub token_address: Option<String>,

    /// 代币符号
    pub token_symbol: String,

    /// 代币名称
    pub token_name: String,

    /// 小数位数
    pub decimals: u8,

    /// 原始余额（wei或最小单位）
    pub balance: String,

    /// 格式化余额（带符号）
    pub balance_formatted: String,

    /// Decimal类型余额
    #[serde(with = "rust_decimal::serde::str")]
    pub balance_decimal: Decimal,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_balance_args_deserialization() {
        let json = r#"{"wallet_address": "0x0000000000000000000000000000000000000000"}"#;
        let args: BalanceArgs = serde_json::from_str(json).unwrap();
        assert_eq!(
            args.wallet_address,
            "0x0000000000000000000000000000000000000000"
        );
        assert!(args.token_address.is_none());
    }

    #[test]
    fn test_balance_args_with_token() {
        let json = r#"{
            "wallet_address": "0x0000000000000000000000000000000000000000",
            "token_address": "0x1111111111111111111111111111111111111111"
        }"#;
        let args: BalanceArgs = serde_json::from_str(json).unwrap();
        assert!(args.token_address.is_some());
    }
}
