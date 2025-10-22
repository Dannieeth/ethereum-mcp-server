//! Anvil Provider
//!
//! 提供与 Anvil (Foundry) 本地测试网络的交互功能
//! 主要用于 swap 模拟，通过修改存储槽位来设置余额和授权

use crate::error::{Error, Result};
use ethers::providers::{Http, Provider};
use ethers::types::{Address, H256, U256};
use serde_json::json;
use std::sync::Arc;

/// Anvil Provider
///
/// 封装与 Anvil fork 网络的交互
pub struct AnvilProvider {
    provider: Arc<Provider<Http>>,
}

impl AnvilProvider {
    /// 创建新的 Anvil Provider
    pub fn new(rpc_url: &str) -> Result<Self> {
        let provider = Provider::<Http>::try_from(rpc_url)
            .map_err(|e| Error::config(format!("Failed to connect to Anvil: {}", e)))?;

        Ok(Self {
            provider: Arc::new(provider),
        })
    }

    /// 获取底层 provider
    pub fn provider(&self) -> Arc<Provider<Http>> {
        self.provider.clone()
    }

    /// 设置存储槽位的值
    ///
    /// 使用 `anvil_setStorageAt` RPC 方法
    ///
    /// # Arguments
    ///
    /// * `address` - 合约地址
    /// * `slot` - 存储槽位（32 字节）
    /// * `value` - 要设置的值（32 字节）
    pub async fn set_storage_at(&self, address: Address, slot: H256, value: H256) -> Result<()> {
        tracing::debug!(
            "Setting storage: address={:?}, slot={:?}, value={:?}",
            address,
            slot,
            value
        );

        // 构造 RPC 请求
        let params = json!([
            format!("{:?}", address),
            format!("{:?}", slot),
            format!("{:?}", value),
        ]);

        // 调用 anvil_setStorageAt
        let result: serde_json::Value = self
            .provider
            .request("anvil_setStorageAt", params)
            .await
            .map_err(|e| Error::internal(format!("anvil_setStorageAt failed: {}", e)))?;

        tracing::debug!("Storage set result: {:?}", result);

        Ok(())
    }

    /// 设置 ERC20 代币余额
    ///
    /// 修改 balanceOf[holder] 的存储槽位
    ///
    /// # Arguments
    ///
    /// * `token_address` - ERC20 代币合约地址
    /// * `holder` - 持有者地址
    /// * `balance` - 要设置的余额
    /// * `balance_slot` - balanceOf mapping 的基础槽位
    pub async fn set_erc20_balance(
        &self,
        token_address: Address,
        holder: Address,
        balance: U256,
        balance_slot: u8,
    ) -> Result<()> {
        use crate::utils::storage_slot::{calculate_balance_slot, encode_storage_value};

        let slot = calculate_balance_slot(holder, balance_slot);
        let value = encode_storage_value(balance);

        self.set_storage_at(token_address, slot, value).await?;

        tracing::info!(
            "Set ERC20 balance: token={:?}, holder={:?}, balance={}",
            token_address,
            holder,
            balance
        );

        Ok(())
    }

    /// 设置 ERC20 代币授权额度
    ///
    /// 修改 allowance[owner][spender] 的存储槽位
    ///
    /// # Arguments
    ///
    /// * `token_address` - ERC20 代币合约地址
    /// * `owner` - 所有者地址
    /// * `spender` - 被授权者地址（通常是 Uniswap Router）
    /// * `allowance` - 要设置的授权额度
    /// * `allowance_slot` - allowance mapping 的基础槽位
    pub async fn set_erc20_allowance(
        &self,
        token_address: Address,
        owner: Address,
        spender: Address,
        allowance: U256,
        allowance_slot: u8,
    ) -> Result<()> {
        use crate::utils::storage_slot::{calculate_allowance_slot, encode_storage_value};

        let slot = calculate_allowance_slot(owner, spender, allowance_slot);
        let value = encode_storage_value(allowance);

        self.set_storage_at(token_address, slot, value).await?;

        tracing::info!(
            "Set ERC20 allowance: token={:?}, owner={:?}, spender={:?}, allowance={}",
            token_address,
            owner,
            spender,
            allowance
        );

        Ok(())
    }

    /// 挖矿（生成一个区块）
    ///
    /// 使用 `evm_mine` RPC 方法
    pub async fn mine(&self) -> Result<()> {
        let _result: serde_json::Value = self
            .provider
            .request("evm_mine", ())
            .await
            .map_err(|e| Error::internal(format!("evm_mine failed: {}", e)))?;

        tracing::debug!("Mined a block");

        Ok(())
    }

    /// 设置下一个区块的时间戳
    ///
    /// 使用 `evm_setNextBlockTimestamp` RPC 方法
    pub async fn set_next_block_timestamp(&self, timestamp: u64) -> Result<()> {
        let params = json!([timestamp]);

        let _result: serde_json::Value = self
            .provider
            .request("evm_setNextBlockTimestamp", params)
            .await
            .map_err(|e| Error::internal(format!("evm_setNextBlockTimestamp failed: {}", e)))?;

        tracing::debug!("Set next block timestamp: {}", timestamp);

        Ok(())
    }

    /// 重置 fork 到指定区块
    ///
    /// 使用 `anvil_reset` RPC 方法
    pub async fn reset(&self, fork_url: &str, block_number: Option<u64>) -> Result<()> {
        let params = if let Some(block) = block_number {
            json!({
                "forking": {
                    "jsonRpcUrl": fork_url,
                    "blockNumber": block
                }
            })
        } else {
            json!({
                "forking": {
                    "jsonRpcUrl": fork_url
                }
            })
        };

        let _result: serde_json::Value = self
            .provider
            .request("anvil_reset", params)
            .await
            .map_err(|e| Error::internal(format!("anvil_reset failed: {}", e)))?;

        tracing::info!("Reset Anvil fork");

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_anvil_provider_creation() {
        // 测试创建 provider（即使 Anvil 未运行也不会失败，因为是延迟连接）
        let result = AnvilProvider::new("http://127.0.0.1:8545");
        assert!(result.is_ok());
    }

    #[tokio::test]
    #[ignore] // 需要运行 Anvil 才能通过
    async fn test_set_storage_at() {
        let anvil = AnvilProvider::new("http://127.0.0.1:8545").unwrap();

        let address = Address::zero();
        let slot = H256::zero();
        let value = H256::from_low_u64_be(12345);

        let result = anvil.set_storage_at(address, slot, value).await;
        assert!(result.is_ok());
    }
}
