//! 钱包管理模块
//!
//! 处理私钥和签名

use crate::error::{Error, Result};
use ethers::signers::{LocalWallet, Signer};
use ethers::types::Address;
use std::str::FromStr;

/// 钱包管理器
#[derive(Debug)]
pub struct WalletManager {
    wallet: LocalWallet,
}

impl WalletManager {
    /// 从私钥创建钱包
    pub fn from_private_key(private_key: &str) -> Result<Self> {
        let wallet = LocalWallet::from_str(private_key)
            .map_err(|e| Error::config(format!("Invalid private key: {}", e)))?;

        Ok(Self { wallet })
    }

    /// 获取钱包地址
    pub fn address(&self) -> Address {
        self.wallet.address()
    }

    /// 获取钱包引用（用于签名）
    pub fn signer(&self) -> &LocalWallet {
        &self.wallet
    }

    /// 获取链ID
    pub fn chain_id(&self) -> u64 {
        self.wallet.chain_id()
    }

    /// 设置链ID
    pub fn with_chain_id(mut self, chain_id: u64) -> Self {
        self.wallet = self.wallet.with_chain_id(chain_id);
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_wallet_from_private_key() {
        // 测试私钥（不要在生产环境使用）
        let private_key = "0x0000000000000000000000000000000000000000000000000000000000000001";
        let wallet = WalletManager::from_private_key(private_key);
        assert!(wallet.is_ok());
    }

    #[test]
    fn test_invalid_private_key() {
        let invalid_key = "invalid_key";
        let wallet = WalletManager::from_private_key(invalid_key);
        assert!(wallet.is_err());
    }
}
