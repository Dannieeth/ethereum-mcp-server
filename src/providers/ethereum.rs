//! Ethereum RPC Provider
//!
//! 处理与Ethereum节点的交互

use crate::contracts::erc20::{ERC20Contract, TokenInfo};
use crate::error::{Error, Result};
use ethers::prelude::*;
use ethers::types::transaction::eip2718::TypedTransaction;
use std::sync::Arc;

/// Ethereum Provider
#[derive(Clone)]
pub struct EthereumProvider {
    /// HTTP Provider客户端
    client: Arc<Provider<Http>>,

    /// 链ID
    chain_id: u64,
}

impl EthereumProvider {
    /// 创建新的Ethereum Provider
    pub async fn new(rpc_url: &str) -> Result<Self> {
        let provider = Provider::<Http>::try_from(rpc_url)
            .map_err(|e| Error::config(format!("Failed to create provider: {}", e)))?;

        // 获取链ID
        let chain_id = provider
            .get_chainid()
            .await
            .map_err(|e| Error::config(format!("Failed to get chain ID: {}", e)))?
            .as_u64();

        tracing::info!("Connected to Ethereum network, chain_id: {}", chain_id);

        Ok(Self {
            client: Arc::new(provider),
            chain_id,
        })
    }

    /// 获取Provider引用
    pub fn client(&self) -> Arc<Provider<Http>> {
        self.client.clone()
    }

    /// 获取链ID
    pub fn chain_id(&self) -> u64 {
        self.chain_id
    }

    /// 获取ETH余额
    pub async fn get_eth_balance(&self, address: Address) -> Result<U256> {
        self.client
            .get_balance(address, None)
            .await
            .map_err(|e| Error::Rpc(e))
    }

    /// 获取ERC20代币余额
    pub async fn get_token_balance(&self, token_address: Address, wallet_address: Address) -> Result<U256> {
        let contract = ERC20Contract::new(token_address, self.client.clone());

        contract
            .balance_of(wallet_address)
            .call()
            .await
            .map_err(|e| Error::contract(format!("Failed to get token balance: {}", e)))
    }

    /// 获取代币信息
    pub async fn get_token_info(&self, token_address: Address) -> Result<TokenInfo> {
        TokenInfo::from_address(token_address, self.client.clone())
            .await
            .map_err(|e| Error::contract(format!("Failed to get token info: {}", e)))
    }

    /// 获取当前区块号
    pub async fn get_block_number(&self) -> Result<U64> {
        self.client
            .get_block_number()
            .await
            .map_err(|e| Error::Rpc(e))
    }

    /// 估算Gas价格
    pub async fn estimate_gas_price(&self) -> Result<U256> {
        self.client
            .get_gas_price()
            .await
            .map_err(|e| Error::Rpc(e))
    }

    /// 估算交易Gas使用量
    pub async fn estimate_gas(&self, tx: &TypedTransaction) -> Result<U256> {
        self.client
            .estimate_gas(tx, None)
            .await
            .map_err(|e| Error::Rpc(e))
    }

    /// 使用eth_call模拟交易执行
    pub async fn call_transaction(&self, tx: &TypedTransaction) -> Result<Bytes> {
        self.client
            .call(tx, None)
            .await
            .map_err(|e| Error::Rpc(e))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // 这些测试需要真实的RPC endpoint
    #[tokio::test]
    #[ignore] // 默认忽略，需要RPC时手动运行
    async fn test_get_block_number() {
        let provider = EthereumProvider::new("https://eth.llamarpc.com")
            .await
            .unwrap();

        let block = provider.get_block_number().await.unwrap();
        assert!(block.as_u64() > 0);
    }
}
