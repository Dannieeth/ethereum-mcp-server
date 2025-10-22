//! 输入验证工具

use crate::error::{Error, Result};
use ethers::types::Address;
use std::str::FromStr;

/// 验证并解析以太坊地址
pub fn validate_address(address: &str) -> Result<Address> {
    Address::from_str(address).map_err(|_| Error::InvalidWalletAddress(address.to_string()))
}

/// 验证并解析代币地址
pub fn validate_token_address(address: &str) -> Result<Address> {
    Address::from_str(address).map_err(|_| Error::InvalidTokenAddress(address.to_string()))
}

/// 验证滑点容差（0-100%）
pub fn validate_slippage(slippage: f64) -> Result<f64> {
    if !(0.0..=100.0).contains(&slippage) {
        return Err(Error::invalid_params(
            "Slippage must be between 0 and 100",
        ));
    }
    Ok(slippage)
}

/// 验证金额（必须大于0）
pub fn validate_amount(amount: &str) -> Result<()> {
    let parsed = amount
        .parse::<f64>()
        .map_err(|_| Error::parse(format!("Invalid amount: {}", amount)))?;

    if parsed <= 0.0 {
        return Err(Error::invalid_params("Amount must be greater than 0"));
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_validate_address() {
        // 有效地址
        let valid = "0x0000000000000000000000000000000000000000";
        assert!(validate_address(valid).is_ok());

        // 无效地址
        let invalid = "not_an_address";
        assert!(validate_address(invalid).is_err());
    }

    #[test]
    fn test_validate_slippage() {
        assert!(validate_slippage(0.5).is_ok());
        assert!(validate_slippage(50.0).is_ok());
        assert!(validate_slippage(101.0).is_err());
        assert!(validate_slippage(-1.0).is_err());
    }

    #[test]
    fn test_validate_amount() {
        assert!(validate_amount("1.5").is_ok());
        assert!(validate_amount("0").is_err());
        assert!(validate_amount("-1").is_err());
        assert!(validate_amount("invalid").is_err());
    }
}
