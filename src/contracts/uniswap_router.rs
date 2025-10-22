//! Uniswap V2 Router 合约接口

use ethers::prelude::*;

// Uniswap V2 Router02 接口
abigen!(
    UniswapV2Router02,
    r#"[
        function factory() external pure returns (address)
        function WETH() external pure returns (address)
        function addLiquidity(address tokenA, address tokenB, uint amountADesired, uint amountBDesired, uint amountAMin, uint amountBMin, address to, uint deadline) external returns (uint amountA, uint amountB, uint liquidity)
        function removeLiquidity(address tokenA, address tokenB, uint liquidity, uint amountAMin, uint amountBMin, address to, uint deadline) external returns (uint amountA, uint amountB)
        function swapExactTokensForTokens(uint amountIn, uint amountOutMin, address[] calldata path, address to, uint deadline) external returns (uint[] memory amounts)
        function swapTokensForExactTokens(uint amountOut, uint amountInMax, address[] calldata path, address to, uint deadline) external returns (uint[] memory amounts)
        function swapExactETHForTokens(uint amountOutMin, address[] calldata path, address to, uint deadline) external payable returns (uint[] memory amounts)
        function swapTokensForExactETH(uint amountOut, uint amountInMax, address[] calldata path, address to, uint deadline) external returns (uint[] memory amounts)
        function swapExactTokensForETH(uint amountIn, uint amountOutMin, address[] calldata path, address to, uint deadline) external returns (uint[] memory amounts)
        function swapETHForExactTokens(uint amountOut, address[] calldata path, address to, uint deadline) external payable returns (uint[] memory amounts)
        function quote(uint amountA, uint reserveA, uint reserveB) external pure returns (uint amountB)
        function getAmountOut(uint amountIn, uint reserveIn, uint reserveOut) external pure returns (uint amountOut)
        function getAmountIn(uint amountOut, uint reserveIn, uint reserveOut) external pure returns (uint amountIn)
        function getAmountsOut(uint amountIn, address[] calldata path) external view returns (uint[] memory amounts)
        function getAmountsIn(uint amountOut, address[] calldata path) external view returns (uint[] memory amounts)
    ]"#,
);

// Uniswap V2 Factory 接口
abigen!(
    UniswapV2Factory,
    r#"[
        function getPair(address tokenA, address tokenB) external view returns (address pair)
        function allPairs(uint) external view returns (address pair)
        function allPairsLength() external view returns (uint)
        function createPair(address tokenA, address tokenB) external returns (address pair)
    ]"#,
);

// Uniswap V2 Pair 接口
abigen!(
    UniswapV2Pair,
    r#"[
        function name() external pure returns (string memory)
        function symbol() external pure returns (string memory)
        function decimals() external pure returns (uint8)
        function totalSupply() external view returns (uint)
        function balanceOf(address owner) external view returns (uint)
        function allowance(address owner, address spender) external view returns (uint)
        function approve(address spender, uint value) external returns (bool)
        function transfer(address to, uint value) external returns (bool)
        function transferFrom(address from, address to, uint value) external returns (bool)
        function MINIMUM_LIQUIDITY() external pure returns (uint)
        function factory() external view returns (address)
        function token0() external view returns (address)
        function token1() external view returns (address)
        function getReserves() external view returns (uint112 reserve0, uint112 reserve1, uint32 blockTimestampLast)
        function price0CumulativeLast() external view returns (uint)
        function price1CumulativeLast() external view returns (uint)
        function kLast() external view returns (uint)
    ]"#,
);

/// Uniswap V2 Router地址（Ethereum Mainnet）
pub const UNISWAP_V2_ROUTER_ADDRESS: &str = "0x7a250d5630B4cF539739dF2C5dAcb4c659F2488D";

/// Uniswap V2 Factory地址（Ethereum Mainnet）
pub const UNISWAP_V2_FACTORY_ADDRESS: &str = "0x5C69bEe701ef814a2B6a3EDD4B1652CB9cc5aA6f";

/// WETH地址（Ethereum Mainnet）
pub const WETH_ADDRESS: &str = "0xC02aaA39b223FE8D0A0e5C4F27eAD9083C756Cc2";

/// 交换路径辅助函数
pub fn build_swap_path(from: Address, to: Address, weth: Address) -> Vec<Address> {
    // 如果from或to是WETH，直接交换
    if from == weth || to == weth {
        vec![from, to]
    } else {
        // 否则通过WETH中转
        vec![from, weth, to]
    }
}
