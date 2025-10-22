//! 智能合约ABI定义模块

pub mod erc20;
pub mod chainlink_feed;
pub mod uniswap_router;

// 导出主要类型，避免模糊的 glob 重新导出
pub use erc20::{ERC20Contract, TokenInfo};
pub use chainlink_feed::{AggregatorV3Interface, FeedRegistryInterface, PriceData, denominations};
pub use uniswap_router::{
    UniswapV2Router02, UniswapV2Factory, UniswapV2Pair,
    UNISWAP_V2_ROUTER_ADDRESS, UNISWAP_V2_FACTORY_ADDRESS, WETH_ADDRESS,
    build_swap_path,
};
