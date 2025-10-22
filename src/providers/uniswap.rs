//! Uniswap Provider
//!
//! 处理与Uniswap V2的交互，包括价格查询和交换模拟

use crate::contracts::uniswap_router::{
    build_swap_path, UniswapV2Factory, UniswapV2Pair, UniswapV2Router02,
    UNISWAP_V2_FACTORY_ADDRESS, UNISWAP_V2_ROUTER_ADDRESS, WETH_ADDRESS,
};
use crate::error::{Error, Result};
use crate::utils::decimal::u256_to_decimal;
use ethers::prelude::*;
use ethers::types::transaction::eip2718::TypedTransaction;
use rust_decimal::Decimal;
use std::str::FromStr;
use std::sync::Arc;

/// Uniswap Provider
pub struct UniswapProvider {
    /// Ethereum客户端
    client: Arc<Provider<Http>>,

    /// Router合约地址
    router_address: Address,

    /// Factory合约地址
    factory_address: Address,

    /// WETH地址
    weth_address: Address,
}

impl UniswapProvider {
    /// 创建新的Uniswap Provider
    pub fn new(client: Arc<Provider<Http>>) -> Result<Self> {
        let router_address = Address::from_str(UNISWAP_V2_ROUTER_ADDRESS)
            .map_err(|_| Error::config("Invalid router address"))?;

        let factory_address = Address::from_str(UNISWAP_V2_FACTORY_ADDRESS)
            .map_err(|_| Error::config("Invalid factory address"))?;

        let weth_address = Address::from_str(WETH_ADDRESS)
            .map_err(|_| Error::config("Invalid WETH address"))?;

        Ok(Self {
            client,
            router_address,
            factory_address,
            weth_address,
        })
    }

    /// 获取交换路径
    pub fn get_swap_path(&self, from_token: Address, to_token: Address) -> Vec<Address> {
        build_swap_path(from_token, to_token, self.weth_address)
    }

    /// 获取交换输出金额
    pub async fn get_amounts_out(&self, amount_in: U256, path: Vec<Address>) -> Result<Vec<U256>> {
        let router = UniswapV2Router02::new(self.router_address, self.client.clone());

        router
            .get_amounts_out(amount_in, path)
            .call()
            .await
            .map_err(|e| Error::contract(format!("Failed to get amounts out: {}", e)))
    }

    /// 获取交换输入金额
    pub async fn get_amounts_in(&self, amount_out: U256, path: Vec<Address>) -> Result<Vec<U256>> {
        let router = UniswapV2Router02::new(self.router_address, self.client.clone());

        router
            .get_amounts_in(amount_out, path)
            .call()
            .await
            .map_err(|e| Error::contract(format!("Failed to get amounts in: {}", e)))
    }

    /// 检查交易对是否存在
    pub async fn get_pair(&self, token_a: Address, token_b: Address) -> Result<Address> {
        let factory = UniswapV2Factory::new(self.factory_address, self.client.clone());

        let pair_address = factory
            .get_pair(token_a, token_b)
            .call()
            .await
            .map_err(|e| Error::contract(format!("Failed to get pair: {}", e)))?;

        // 检查pair是否存在（地址不为0）
        if pair_address == Address::zero() {
            return Err(Error::PoolNotFound(
                format!("{:?}", token_a),
                format!("{:?}", token_b),
            ));
        }

        Ok(pair_address)
    }

    /// 获取流动性池储备量
    pub async fn get_reserves(
        &self,
        token_a: Address,
        token_b: Address,
    ) -> Result<(U256, U256)> {
        let pair_address = self.get_pair(token_a, token_b).await?;
        let pair = UniswapV2Pair::new(pair_address, self.client.clone());

        let (reserve0, reserve1, _timestamp) = pair
            .get_reserves()
            .call()
            .await
            .map_err(|e| Error::contract(format!("Failed to get reserves: {}", e)))?;

        // 获取token0和token1
        let token0_call = pair.token_0();
        let token1_call = pair.token_1();

        let (token0, _token1) = tokio::try_join!(
            token0_call.call(),
            token1_call.call(),
        )
        .map_err(|e| Error::contract(format!("Failed to get tokens: {}", e)))?;

        // 根据token顺序返回正确的储备量
        let (reserve_a, reserve_b) = if token_a == token0 {
            (U256::from(reserve0), U256::from(reserve1))
        } else {
            (U256::from(reserve1), U256::from(reserve0))
        };

        Ok((reserve_a, reserve_b))
    }

    /// 构建交换交易（用于模拟）
    pub async fn build_swap_transaction(
        &self,
        from_token: Address,
        to_token: Address,
        amount_in: U256,
        min_amount_out: U256,
        recipient: Address,
        deadline: U256,
    ) -> Result<TypedTransaction> {
        let router = UniswapV2Router02::new(self.router_address, self.client.clone());
        let path = self.get_swap_path(from_token, to_token);

        // 构建交易数据
        let call = router.swap_exact_tokens_for_tokens(
            amount_in,
            min_amount_out,
            path,
            recipient,
            deadline,
        );

        // 构建TypedTransaction
        let tx = call.tx;

        Ok(tx)
    }

    /// 计算考虑滑点的最小输出
    pub fn calculate_min_amount_out(amount_out: U256, slippage_percent: f64) -> U256 {
        let slippage_multiplier = 1.0 - (slippage_percent / 100.0);
        let amount_decimal = u256_to_decimal(amount_out, 0);
        let min_amount = amount_decimal * Decimal::from_f64_retain(slippage_multiplier).unwrap();

        // 去掉小数部分，只保留整数
        let min_amount_int = min_amount.trunc();
        U256::from_dec_str(&min_amount_int.to_string()).unwrap_or(amount_out)
    }

    /// 获取WETH地址
    pub fn weth_address(&self) -> Address {
        self.weth_address
    }

    /// 获取Router地址
    pub fn router_address(&self) -> Address {
        self.router_address
    }
}

/// 交换模拟结果
#[derive(Debug, Clone)]
pub struct SwapSimulation {
    /// 输入金额
    pub amount_in: U256,

    /// 预估输出金额
    pub amount_out: U256,

    /// 最小输出金额（考虑滑点）
    pub min_amount_out: U256,

    /// 价格影响（百分比）
    pub price_impact: f64,

    /// 预估Gas使用量
    pub estimated_gas: U256,

    /// Gas价格
    pub gas_price: U256,

    /// 交换路径
    pub path: Vec<Address>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_calculate_min_amount_out() {
        let amount = U256::from(1000000u64);
        let min_amount = UniswapProvider::calculate_min_amount_out(amount, 0.5);

        // 0.5% slippage = 99.5% of original ≈ 995000
        // 由于浮点数和 Decimal 精度问题，允许小的误差
        assert!(min_amount < amount, "min_amount should be less than amount");
        assert!(min_amount >= U256::from(994999u64), "min_amount should be at least 994999");
        assert!(min_amount <= U256::from(995000u64), "min_amount should be at most 995000");
    }
}
