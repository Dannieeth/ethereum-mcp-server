//! ERC20 存储槽位计算
//!
//! 计算 ERC20 合约的存储槽位，用于 anvil_setStorageAt

use ethers::types::{Address, H256, U256};
use ethers::utils::keccak256;

/// ERC20 标准存储槽位
#[derive(Debug, Clone, Copy)]
pub struct Erc20StorageSlots {
    /// balanceOf mapping 的基础槽位
    pub balance_slot: u8,
    /// allowance mapping 的基础槽位
    pub allowance_slot: u8,
}

impl Default for Erc20StorageSlots {
    fn default() -> Self {
        // 标准 OpenZeppelin ERC20 实现
        Self {
            balance_slot: 0,   // balances mapping 通常在 slot 0
            allowance_slot: 1, // allowances mapping 通常在 slot 1
        }
    }
}

impl Erc20StorageSlots {
    /// 创建自定义槽位配置
    pub fn new(balance_slot: u8, allowance_slot: u8) -> Self {
        Self {
            balance_slot,
            allowance_slot,
        }
    }

    /// USDC 的存储槽位
    pub fn usdc() -> Self {
        Self {
            balance_slot: 9,  // USDC balances 在 slot 9
            allowance_slot: 10, // USDC allowances 在 slot 10
        }
    }

    /// DAI 的存储槽位
    pub fn dai() -> Self {
        Self {
            balance_slot: 2,  // DAI balances 在 slot 2
            allowance_slot: 3, // DAI allowances 在 slot 3
        }
    }
}

/// 计算 balanceOf[address] 的存储槽位
///
/// 存储槽位计算：keccak256(abi.encode(address, slot))
pub fn calculate_balance_slot(address: Address, base_slot: u8) -> H256 {
    let mut data = [0u8; 64];

    // 左填充地址到 32 字节
    data[12..32].copy_from_slice(address.as_bytes());

    // 右侧是槽位（32 字节）
    data[63] = base_slot;

    H256::from(keccak256(&data))
}

/// 计算 allowance[owner][spender] 的存储槽位
///
/// 存储槽位计算：keccak256(abi.encode(spender, keccak256(abi.encode(owner, slot))))
pub fn calculate_allowance_slot(owner: Address, spender: Address, base_slot: u8) -> H256 {
    // 第一步：计算 keccak256(owner || base_slot)
    let mut inner_data = [0u8; 64];
    inner_data[12..32].copy_from_slice(owner.as_bytes());
    inner_data[63] = base_slot;
    let inner_hash = keccak256(&inner_data);

    // 第二步：计算 keccak256(spender || inner_hash)
    let mut outer_data = [0u8; 64];
    outer_data[12..32].copy_from_slice(spender.as_bytes());
    outer_data[32..64].copy_from_slice(&inner_hash);

    H256::from(keccak256(&outer_data))
}

/// 将 U256 编码为 32 字节存储值（大端序）
pub fn encode_storage_value(value: U256) -> H256 {
    let mut bytes = [0u8; 32];
    value.to_big_endian(&mut bytes);
    H256::from(bytes)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::str::FromStr;

    #[test]
    fn test_calculate_balance_slot() {
        // 测试地址
        let address = Address::from_str("0xd8dA6BF26964aF9D7eEd9e03E53415D37aA96045").unwrap();
        let slot = calculate_balance_slot(address, 0);

        // 验证槽位计算结果（不为零）
        assert_ne!(slot, H256::zero());

        // 槽位应该是确定性的
        let slot2 = calculate_balance_slot(address, 0);
        assert_eq!(slot, slot2);
    }

    #[test]
    fn test_calculate_allowance_slot() {
        let owner = Address::from_str("0xd8dA6BF26964aF9D7eEd9e03E53415D37aA96045").unwrap();
        let spender = Address::from_str("0x7a250d5630B4cF539739dF2C5dAcb4c659F2488D").unwrap(); // Uniswap Router

        let slot = calculate_allowance_slot(owner, spender, 1);

        // 验证槽位计算结果
        assert_ne!(slot, H256::zero());

        // 槽位应该是确定性的
        let slot2 = calculate_allowance_slot(owner, spender, 1);
        assert_eq!(slot, slot2);
    }

    #[test]
    fn test_encode_storage_value() {
        // 测试编码最大 U256 值
        let max_value = U256::MAX;
        let encoded = encode_storage_value(max_value);

        // 所有字节都应该是 0xFF
        assert_eq!(encoded.as_bytes(), &[0xFF; 32]);
    }

    #[test]
    fn test_encode_storage_value_zero() {
        let zero = U256::zero();
        let encoded = encode_storage_value(zero);

        assert_eq!(encoded, H256::zero());
    }

    #[test]
    fn test_erc20_storage_slots_default() {
        let slots = Erc20StorageSlots::default();
        assert_eq!(slots.balance_slot, 0);
        assert_eq!(slots.allowance_slot, 1);
    }

    #[test]
    fn test_erc20_storage_slots_usdc() {
        let slots = Erc20StorageSlots::usdc();
        assert_eq!(slots.balance_slot, 9);
        assert_eq!(slots.allowance_slot, 10);
    }

    #[test]
    fn test_different_addresses_different_slots() {
        let addr1 = Address::from_str("0xd8dA6BF26964aF9D7eEd9e03E53415D37aA96045").unwrap();
        let addr2 = Address::from_str("0x0000000000000000000000000000000000000001").unwrap();

        let slot1 = calculate_balance_slot(addr1, 0);
        let slot2 = calculate_balance_slot(addr2, 0);

        // 不同地址应该产生不同的槽位
        assert_ne!(slot1, slot2);
    }
}
