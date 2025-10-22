//! 代币交换模拟服务
//!
//! 使用直接 eth_call 进行模拟 gas 估算

use crate::error::{Error, Result};
use crate::providers::{EthereumProvider, UniswapProvider};
use crate::utils::{decimal_to_u256, u256_to_decimal, validate_slippage, validate_token_address};
use ethers::types::{Address, U256};
use rust_decimal::Decimal;
use rust_decimal::prelude::ToPrimitive;
use serde::{Deserialize, Serialize};
use std::sync::Arc;

/// 交换模拟服务
pub struct SwapService {
    eth_provider: Arc<EthereumProvider>,
    uniswap_provider: Arc<UniswapProvider>,
}

impl SwapService {
    /// 创建新的 Swap Service
    ///
    /// # Arguments
    ///
    /// * `eth_provider` - Ethereum RPC provider
    /// * `uniswap_provider` - Uniswap provider
    pub fn new(
        eth_provider: Arc<EthereumProvider>,
        uniswap_provider: Arc<UniswapProvider>,
    ) -> Self {
        Self {
            eth_provider,
            uniswap_provider,
        }
    }

    /// 模拟代币交换
    ///
    /// 使用 eth_call 方案进行 gas 估算
    pub async fn simulate_swap(&self, args: SwapArgs) -> Result<SwapResult> {
        // 1. 验证参数
        let from_token = validate_token_address(&args.from_token)?;
        let to_token = validate_token_address(&args.to_token)?;
        let slippage = validate_slippage(args.slippage_tolerance)?;

        // 2. 获取代币信息以确定小数位
        let (from_info, to_info) = tokio::try_join!(
            self.eth_provider.get_token_info(from_token),
            self.eth_provider.get_token_info(to_token)
        )?;

        // 3. 解析金额（从字符串转为U256）
        let amount_in_decimal = Decimal::from_str_exact(&args.amount)
            .map_err(|_| Error::parse(format!("Invalid amount: {}", args.amount)))?;

        let amount_in = decimal_to_u256(amount_in_decimal, from_info.decimals);

        // 4. 获取交换路径和预估输出
        let path = self.uniswap_provider.get_swap_path(from_token, to_token);

        let amounts = self
            .uniswap_provider
            .get_amounts_out(amount_in, path.clone())
            .await?;

        let amount_out = amounts
            .last()
            .copied()
            .ok_or_else(|| Error::internal("No output amount"))?;

        // 5. 计算最小输出（考虑滑点）
        let min_amount_out =
            UniswapProvider::calculate_min_amount_out(amount_out, slippage);

        // 6. 计算价格影响
        let price_impact = self
            .calculate_price_impact(from_token, to_token, amount_in, amount_out, &from_info.decimals, &to_info.decimals)
            .await?;

        // 7. 构建交易并估算Gas
        let deadline = U256::from(u64::MAX); // 模拟时使用最大deadline
        let recipient = Address::zero(); // 模拟时使用零地址

        let tx = self
            .uniswap_provider
            .build_swap_transaction(
                from_token,
                to_token,
                amount_in,
                min_amount_out,
                recipient,
                deadline,
            )
            .await?;

        // 8. 估算Gas
        let (estimated_gas, gas_price) = tokio::try_join!(
            self.eth_provider.estimate_gas(&tx),
            self.eth_provider.estimate_gas_price()
        )?;

        let gas_cost = estimated_gas * gas_price;

        // 9. 格式化结果
        Ok(SwapResult {
            from_token: args.from_token.clone(),
            to_token: args.to_token.clone(),
            from_symbol: from_info.symbol.clone(),
            to_symbol: to_info.symbol.clone(),
            amount_in: amount_in.to_string(),
            amount_in_formatted: format!(
                "{} {}",
                u256_to_decimal(amount_in, from_info.decimals),
                from_info.symbol
            ),
            amount_out: amount_out.to_string(),
            amount_out_formatted: format!(
                "{} {}",
                u256_to_decimal(amount_out, to_info.decimals),
                to_info.symbol
            ),
            min_amount_out: min_amount_out.to_string(),
            min_amount_out_formatted: format!(
                "{} {}",
                u256_to_decimal(min_amount_out, to_info.decimals),
                to_info.symbol
            ),
            price_impact,
            slippage_tolerance: slippage,
            path: path.iter().map(|addr| format!("{:?}", addr)).collect(),
            estimated_gas: estimated_gas.to_string(),
            gas_price: gas_price.to_string(),
            gas_cost: gas_cost.to_string(),
            gas_cost_eth: u256_to_decimal(gas_cost, 18),
            simulation_successful: true,
            simulation_method: "basic".to_string(),
        })
    }

    /// 计算价格影响
    async fn calculate_price_impact(
        &self,
        from_token: Address,
        to_token: Address,
        amount_in: U256,
        amount_out: U256,
        from_decimals: &u8,
        to_decimals: &u8,
    ) -> Result<f64> {
        // 获取储备量
        let (reserve_in, reserve_out) = self
            .uniswap_provider
            .get_reserves(from_token, to_token)
            .await?;

        // 计算当前价格（储备量比率）
        let current_price = u256_to_decimal(reserve_out, *to_decimals).to_f64().unwrap()
            / u256_to_decimal(reserve_in, *from_decimals).to_f64().unwrap();

        // 计算执行价格（实际交换比率）
        let execution_price = u256_to_decimal(amount_out, *to_decimals).to_f64().unwrap()
            / u256_to_decimal(amount_in, *from_decimals).to_f64().unwrap();

        // 价格影响 = (执行价格 - 当前价格) / 当前价格 * 100
        let price_impact = ((execution_price - current_price) / current_price).abs() * 100.0;

        Ok(price_impact)
    }
}

/// 交换参数
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct SwapArgs {
    /// 源代币地址
    pub from_token: String,

    /// 目标代币地址
    pub to_token: String,

    /// 交换金额（按源代币单位）
    pub amount: String,

    /// 滑点容差（百分比，0-100）
    pub slippage_tolerance: f64,
}

/// 交换模拟结果
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SwapResult {
    /// 源代币地址
    pub from_token: String,

    /// 目标代币地址
    pub to_token: String,

    /// 源代币符号
    pub from_symbol: String,

    /// 目标代币符号
    pub to_symbol: String,

    /// 输入金额（原始值）
    pub amount_in: String,

    /// 输入金额（格式化）
    pub amount_in_formatted: String,

    /// 预估输出金额（原始值）
    pub amount_out: String,

    /// 预估输出金额（格式化）
    pub amount_out_formatted: String,

    /// 最小输出金额（原始值）
    pub min_amount_out: String,

    /// 最小输出金额（格式化）
    pub min_amount_out_formatted: String,

    /// 价格影响（百分比）
    pub price_impact: f64,

    /// 滑点容差（百分比）
    pub slippage_tolerance: f64,

    /// 交换路径
    pub path: Vec<String>,

    /// 预估Gas使用量
    pub estimated_gas: String,

    /// Gas价格
    pub gas_price: String,

    /// Gas总成本（wei）
    pub gas_cost: String,

    /// Gas成本（ETH）
    #[serde(with = "rust_decimal::serde::str")]
    pub gas_cost_eth: Decimal,

    /// 模拟是否成功
    pub simulation_successful: bool,

    /// 模拟方法（"basic" 或 "anvil_fork"）
    pub simulation_method: String,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_swap_args_deserialization() {
        let json = r#"{
            "from_token": "0xA0b86991c6218b36c1d19D4a2e9Eb0cE3606eB48",
            "to_token": "0x6B175474E89094C44Da98b954EedeAC495271d0F",
            "amount": "100",
            "slippage_tolerance": 0.5
        }"#;

        let args: SwapArgs = serde_json::from_str(json).unwrap();
        assert_eq!(args.amount, "100");
        assert_eq!(args.slippage_tolerance, 0.5);
    }

}
