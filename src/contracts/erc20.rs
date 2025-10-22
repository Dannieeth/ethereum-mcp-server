//! ERC20 代币合约接口
//!
//! 使用ethers的abigen宏生成合约绑定

use ethers::prelude::*;

// 使用abigen生成ERC20合约绑定
abigen!(
    ERC20Contract,
    r#"[
        function name() external view returns (string)
        function symbol() external view returns (string)
        function decimals() external view returns (uint8)
        function totalSupply() external view returns (uint256)
        function balanceOf(address account) external view returns (uint256)
        function transfer(address recipient, uint256 amount) external returns (bool)
        function allowance(address owner, address spender) external view returns (uint256)
        function approve(address spender, uint256 amount) external returns (bool)
        function transferFrom(address sender, address recipient, uint256 amount) external returns (bool)
        event Transfer(address indexed from, address indexed to, uint256 value)
        event Approval(address indexed owner, address indexed spender, uint256 value)
    ]"#,
);

/// ERC20代币信息
#[derive(Debug, Clone)]
pub struct TokenInfo {
    pub address: Address,
    pub name: String,
    pub symbol: String,
    pub decimals: u8,
}

impl TokenInfo {
    /// 从合约地址获取代币信息
    pub async fn from_address<M: Middleware>(
        address: Address,
        client: std::sync::Arc<M>,
    ) -> Result<Self, ContractError<M>> {
        let contract = ERC20Contract::new(address, client);

        // 并发获取代币信息
        let name_call = contract.name();
        let symbol_call = contract.symbol();
        let decimals_call = contract.decimals();

        let (name, symbol, decimals) = tokio::try_join!(
            name_call.call(),
            symbol_call.call(),
            decimals_call.call(),
        )?;

        Ok(Self {
            address,
            name,
            symbol,
            decimals,
        })
    }
}
