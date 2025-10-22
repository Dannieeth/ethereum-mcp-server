//! Chainlink Price Feed 合约接口
//!
//! Chainlink Aggregator V3 接口

use ethers::prelude::*;

// Chainlink Aggregator V3 接口
abigen!(
    AggregatorV3Interface,
    r#"[
        function decimals() external view returns (uint8)
        function description() external view returns (string)
        function version() external view returns (uint256)
        function getRoundData(uint80 _roundId) external view returns (uint80 roundId, int256 answer, uint256 startedAt, uint256 updatedAt, uint80 answeredInRound)
        function latestRoundData() external view returns (uint80 roundId, int256 answer, uint256 startedAt, uint256 updatedAt, uint80 answeredInRound)
    ]"#,
);

// Chainlink Feed Registry接口（用于查找price feed）
abigen!(
    FeedRegistryInterface,
    r#"[
        function decimals(address base, address quote) external view returns (uint8)
        function description(address base, address quote) external view returns (string)
        function version(address base, address quote) external view returns (uint256)
        function latestRoundData(address base, address quote) external view returns (uint80 roundId, int256 answer, uint256 startedAt, uint256 updatedAt, uint80 answeredInRound)
        function getRoundData(address base, address quote, uint80 _roundId) external view returns (uint80 roundId, int256 answer, uint256 startedAt, uint256 updatedAt, uint80 answeredInRound)
        function getFeed(address base, address quote) external view returns (address aggregator)
    ]"#,
);

/// 价格数据
#[derive(Debug, Clone)]
pub struct PriceData {
    pub round_id: u128,
    pub answer: I256,
    pub started_at: U256,
    pub updated_at: U256,
    pub answered_in_round: u128,
    pub decimals: u8,
}

impl PriceData {
    /// 获取价格值（考虑小数位）
    pub fn price(&self) -> f64 {
        // 将 I256 转换为 f64
        let answer_i128 = self.answer.as_i128();
        answer_i128 as f64 / 10f64.powi(self.decimals as i32)
    }

    /// 检查数据是否过期（超过1小时）
    pub fn is_stale(&self, threshold_secs: u64) -> bool {
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_secs();

        let updated_at_secs = self.updated_at.as_u64();
        now - updated_at_secs > threshold_secs
    }
}

/// Chainlink特殊地址（用于Feed Registry）
pub mod denominations {
    use ethers::types::Address;
    use std::str::FromStr;

    /// ETH地址（在Feed Registry中使用）
    pub fn eth() -> Address {
        Address::from_str("0xEeeeeEeeeEeEeeEeEeEeeEEEeeeeEeeeeeeeEEeE").unwrap()
    }

    /// USD地址（在Feed Registry中使用）
    pub fn usd() -> Address {
        Address::from_str("0x0000000000000000000000000000000000000348").unwrap()
    }

    /// BTC地址（在Feed Registry中使用）
    pub fn btc() -> Address {
        Address::from_str("0xbBbBBBBbbBBBbbbBbbBbbbbBBbBbbbbBbBbbBBbB").unwrap()
    }
}
