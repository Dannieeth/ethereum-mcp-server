//! 精度处理工具
//!
//! 处理以太坊中的大数和小数转换

use ethers::types::U256;
use rust_decimal::Decimal;
use std::str::FromStr;

/// 将U256转换为Decimal（考虑小数位数）
pub fn u256_to_decimal(value: U256, decimals: u8) -> Decimal {
    let value_str = value.to_string();
    let decimal_value = Decimal::from_str(&value_str).unwrap_or(Decimal::ZERO);

    let divisor = Decimal::from(10u64.pow(decimals as u32));
    decimal_value / divisor
}

/// 将Decimal转换为U256（考虑小数位数）
pub fn decimal_to_u256(value: Decimal, decimals: u8) -> U256 {
    let multiplier = Decimal::from(10u64.pow(decimals as u32));
    let scaled = value * multiplier;

    // 转换为字符串，去掉小数点
    let scaled_str = scaled.trunc().to_string();
    U256::from_dec_str(&scaled_str).unwrap_or(U256::zero())
}

/// 格式化余额显示
pub fn format_balance(value: U256, decimals: u8, symbol: &str) -> String {
    let decimal_value = u256_to_decimal(value, decimals);
    format!("{} {}", decimal_value, symbol)
}

/// 格式化价格显示（保留6位小数）
pub fn format_price(value: Decimal) -> String {
    format!("{:.6}", value)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_u256_to_decimal() {
        // 1 ETH = 1_000_000_000_000_000_000 wei
        let one_eth = U256::from_dec_str("1000000000000000000").unwrap();
        let decimal = u256_to_decimal(one_eth, 18);
        assert_eq!(decimal, Decimal::ONE);
    }

    #[test]
    fn test_decimal_to_u256() {
        let one_eth = Decimal::ONE;
        let wei = decimal_to_u256(one_eth, 18);
        assert_eq!(wei, U256::from_dec_str("1000000000000000000").unwrap());
    }

    #[test]
    fn test_format_balance() {
        let balance = U256::from_dec_str("1500000000000000000").unwrap();
        let formatted = format_balance(balance, 18, "ETH");
        // Decimal 会格式化为 1.50，不是 1.5
        assert!(formatted.starts_with("1.5"));
        assert!(formatted.ends_with(" ETH"));
    }
}
