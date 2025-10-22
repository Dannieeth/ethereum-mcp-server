//! Chainlink Price Feed Provider
//!
//! 提供Chainlink价格预言机数据，带缓存支持
//!
//! 缓存策略：
//! - 使用moka异步缓存（可替换为Redis以支持分布式部署）
//! - 价格数据缓存TTL可配置（默认60秒）
//! - 缓存key格式："{token_address}:{quote_currency}"

use crate::contracts::chainlink_feed::{AggregatorV3Interface, FeedRegistryInterface, PriceData};
use crate::error::{Error, Result};
use ethers::prelude::*;
use moka::future::Cache;
use std::collections::HashMap;
use std::str::FromStr;
use std::sync::Arc;
use std::time::Duration;

/// Chainlink Provider
pub struct ChainlinkProvider {
    /// Ethereum客户端
    client: Arc<Provider<Http>>,

    /// Feed Registry合约（可选）
    feed_registry_address: Option<Address>,

    /// 预配置的Price Feed地址映射
    /// Key格式: "{token_symbol}/USD" 或 "{token_address}/USD"
    price_feeds: HashMap<String, Address>,

    /// 价格缓存（Moka）
    /// 未来可替换为Redis: Arc<redis::aio::ConnectionManager>
    price_cache: Cache<String, PriceData>,
}

impl ChainlinkProvider {
    /// 创建新的Chainlink Provider
    pub async fn new(
        client: Arc<Provider<Http>>,
        feed_registry_address: Option<String>,
        cache_ttl: Duration,
        cache_capacity: u64,
    ) -> Result<Self> {
        let feed_registry_address = feed_registry_address
            .map(|addr| {
                Address::from_str(&addr)
                    .map_err(|_| Error::config(format!("Invalid feed registry address: {}", addr)))
            })
            .transpose()?;

        // 初始化预配置的Price Feeds（Ethereum Mainnet）
        let price_feeds = Self::init_default_price_feeds();

        // 创建Moka缓存
        // 注意：如需分布式部署，替换为Redis客户端
        let price_cache = Cache::builder()
            .max_capacity(cache_capacity)
            .time_to_live(cache_ttl)
            .build();

        tracing::info!(
            "Chainlink provider initialized with {} price feeds, cache TTL: {:?}",
            price_feeds.len(),
            cache_ttl
        );

        Ok(Self {
            client,
            feed_registry_address,
            price_feeds,
            price_cache,
        })
    }

    /// 初始化默认的Price Feed地址（Ethereum Mainnet）
    fn init_default_price_feeds() -> HashMap<String, Address> {
        let mut feeds = HashMap::new();

        // 主要代币的Chainlink Price Feed地址
        let feed_list = vec![
            ("ETH/USD", "0x5f4eC3Df9cbd43714FE2740f5E3616155c5b8419"),
            ("BTC/USD", "0xF4030086522a5bEEa4988F8cA5B36dbC97BeE88c"),
            ("USDC/USD", "0x8fFfFfd4AfB6115b954Bd326cbe7B4BA576818f6"),
            ("USDT/USD", "0x3E7d1eAB13ad0104d2750B8863b489D65364e32D"),
            ("DAI/USD", "0xAed0c38402a5d19df6E4c03F4E2DceD6e29c1ee9"),
            ("LINK/USD", "0x2c1d072e956AFFC0D435Cb7AC38EF18d24d9127c"),
            ("UNI/USD", "0x553303d460EE0afB37EdFf9bE42922D8FF63220e"),
            ("AAVE/USD", "0x547a514d5e3769680Ce22B2361c10Ea13619e8a9"),
            ("WBTC/USD", "0xF4030086522a5bEEa4988F8cA5B36dbC97BeE88c"), // 使用BTC feed
        ];

        for (pair, address) in feed_list {
            if let Ok(addr) = Address::from_str(address) {
                feeds.insert(pair.to_string(), addr);
            }
        }

        feeds
    }

    /// 获取最新价格数据
    pub async fn get_latest_price(&self, token_symbol: &str) -> Result<PriceData> {
        let cache_key = format!("{}/USD", token_symbol.to_uppercase());

        // 1. 尝试从缓存获取
        // 注意：如使用Redis，替换为: self.redis_get(&cache_key).await
        if let Some(cached) = self.price_cache.get(&cache_key).await {
            tracing::debug!("Cache hit for {}", cache_key);
            return Ok(cached);
        }

        // 2. 从Chainlink获取
        tracing::debug!("Cache miss for {}, fetching from Chainlink", cache_key);
        let feed_address = self.get_price_feed_address(&cache_key)?;
        let price_data = self.fetch_price_from_feed(feed_address).await?;

        // 3. 写入缓存
        // 注意：如使用Redis，替换为: self.redis_set(&cache_key, &price_data).await
        self.price_cache.insert(cache_key.clone(), price_data.clone()).await;

        Ok(price_data)
    }

    /// 根据代币地址获取价格
    pub async fn get_price_by_address(&self, token_address: Address) -> Result<PriceData> {
        let cache_key = format!("{:?}/USD", token_address);

        // 尝试从缓存获取
        if let Some(cached) = self.price_cache.get(&cache_key).await {
            return Ok(cached);
        }

        // 如果有Feed Registry，使用它查找
        if let Some(registry_addr) = self.feed_registry_address {
            let price_data = self
                .fetch_price_from_registry(registry_addr, token_address)
                .await?;

            self.price_cache.insert(cache_key, price_data.clone()).await;
            return Ok(price_data);
        }

        Err(Error::PriceFeedNotFound(format!("{:?}", token_address)))
    }

    /// 从Price Feed获取价格
    async fn fetch_price_from_feed(&self, feed_address: Address) -> Result<PriceData> {
        let contract = AggregatorV3Interface::new(feed_address, self.client.clone());

        // 并发获取数据和decimals
        let round_data_call = contract.latest_round_data();
        let decimals_call = contract.decimals();

        let (round_data, decimals) = tokio::try_join!(
            round_data_call.call(),
            decimals_call.call(),
        )
        .map_err(|e| Error::contract(format!("Failed to fetch price data: {}", e)))?;

        Ok(PriceData {
            round_id: round_data.0,
            answer: round_data.1,
            started_at: round_data.2,
            updated_at: round_data.3,
            answered_in_round: round_data.4,
            decimals,
        })
    }

    /// 从Feed Registry获取价格
    async fn fetch_price_from_registry(
        &self,
        registry_address: Address,
        token_address: Address,
    ) -> Result<PriceData> {
        let registry = FeedRegistryInterface::new(registry_address, self.client.clone());

        // USD地址
        let usd = Address::from_str("0x0000000000000000000000000000000000000348").unwrap();

        // 并发获取数据和decimals
        let round_data_call = registry.latest_round_data(token_address, usd);
        let decimals_call = registry.decimals(token_address, usd);

        let (round_data, decimals) = tokio::try_join!(
            round_data_call.call(),
            decimals_call.call(),
        )
        .map_err(|e| Error::contract(format!("Failed to fetch from registry: {}", e)))?;

        Ok(PriceData {
            round_id: round_data.0,
            answer: round_data.1,
            started_at: round_data.2,
            updated_at: round_data.3,
            answered_in_round: round_data.4,
            decimals,
        })
    }

    /// 获取Price Feed地址
    fn get_price_feed_address(&self, pair: &str) -> Result<Address> {
        self.price_feeds
            .get(pair)
            .copied()
            .ok_or_else(|| Error::PriceFeedNotFound(pair.to_string()))
    }

    /// 清除缓存（用于测试或手动刷新）
    pub async fn clear_cache(&self) {
        self.price_cache.invalidate_all();
        // 如使用Redis: self.redis_flush().await
    }

    // ========== 未来扩展：Redis实现 ==========
    //
    // 当需要支持分布式部署时，替换moka为redis：
    //
    // use redis::AsyncCommands;
    //
    // async fn redis_get(&self, key: &str) -> Option<PriceData> {
    //     let mut conn = self.redis_client.get_async_connection().await.ok()?;
    //     let data: String = conn.get(key).await.ok()?;
    //     serde_json::from_str(&data).ok()
    // }
    //
    // async fn redis_set(&self, key: &str, value: &PriceData) -> Result<()> {
    //     let mut conn = self.redis_client.get_async_connection().await?;
    //     let serialized = serde_json::to_string(value)?;
    //     conn.set_ex(key, serialized, self.cache_ttl.as_secs()).await?;
    //     Ok(())
    // }
    //
    // async fn redis_flush(&self) -> Result<()> {
    //     let mut conn = self.redis_client.get_async_connection().await?;
    //     redis::cmd("FLUSHDB").query_async(&mut conn).await?;
    //     Ok(())
    // }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_cache_ttl() {
        let client = Arc::new(Provider::<Http>::try_from("http://localhost:8545").unwrap());
        let provider = ChainlinkProvider::new(
            client,
            None,
            Duration::from_secs(1),
            100,
        )
        .await
        .unwrap();

        // 测试缓存过期
        let key = "TEST/USD".to_string();
        let test_data = PriceData {
            round_id: 1,
            answer: I256::from(100000000),
            started_at: U256::from(0),
            updated_at: U256::from(0),
            answered_in_round: 1,
            decimals: 8,
        };

        provider.price_cache.insert(key.clone(), test_data).await;
        assert!(provider.price_cache.get(&key).await.is_some());

        tokio::time::sleep(Duration::from_secs(2)).await;
        assert!(provider.price_cache.get(&key).await.is_none());
    }
}
