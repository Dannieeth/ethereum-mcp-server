//! MCP请求处理器

use crate::error::{Error, Result};
use crate::mcp::schema::{get_tools_list, ToolCallRequest, ToolCallResponse, ToolsListResponse};
use crate::providers::{ChainlinkProvider, EthereumProvider, UniswapProvider};
use crate::services::{BalanceArgs, BalanceService, PriceArgs, PriceService, SwapArgs, SwapService};
use serde_json::Value;
use std::sync::Arc;

/// MCP处理器
pub struct McpHandler {
    balance_service: BalanceService,
    price_service: PriceService,
    swap_service: SwapService,
}

impl McpHandler {
    /// 创建新的处理器
    pub fn new(
        eth_provider: Arc<EthereumProvider>,
        chainlink_provider: Arc<ChainlinkProvider>,
        uniswap_provider: Arc<UniswapProvider>,
    ) -> Self {
        Self {
            balance_service: BalanceService::new(eth_provider.clone()),
            price_service: PriceService::new(chainlink_provider),
            swap_service: SwapService::new(eth_provider, uniswap_provider),
        }
    }

    /// 处理tools/list请求
    pub async fn handle_tools_list(&self) -> Result<Value> {
        let tools = get_tools_list();
        let response = ToolsListResponse { tools };
        serde_json::to_value(response).map_err(|e| Error::Serialization(e))
    }

    /// 处理tools/call请求
    pub async fn handle_tool_call(&self, params: Value) -> Result<Value> {
        // 解析工具调用请求
        let request: ToolCallRequest = serde_json::from_value(params)
            .map_err(|e| Error::invalid_params(format!("Invalid tool call request: {}", e)))?;

        tracing::info!("Calling tool: {}", request.name);

        // 路由到对应的工具处理函数
        let result = match request.name.as_str() {
            "get_balance" => self.call_get_balance(request.arguments).await,
            "get_token_price" => self.call_get_token_price(request.arguments).await,
            "swap_tokens" => self.call_swap_tokens(request.arguments).await,
            _ => Err(Error::ToolNotFound(request.name)),
        };

        // 转换结果为MCP响应格式
        match result {
            Ok(tool_result) => {
                let response = ToolCallResponse::success(tool_result);
                serde_json::to_value(response).map_err(|e| Error::Serialization(e))
            }
            Err(e) => {
                tracing::error!("Tool call error: {}", e);
                let response = ToolCallResponse::error(e.to_string());
                serde_json::to_value(response).map_err(|e| Error::Serialization(e))
            }
        }
    }

    /// 调用get_balance工具
    async fn call_get_balance(&self, arguments: Value) -> Result<Value> {
        let args: BalanceArgs = serde_json::from_value(arguments)
            .map_err(|e| Error::invalid_params(format!("Invalid balance args: {}", e)))?;

        let result = self.balance_service.get_balance(args).await?;
        serde_json::to_value(result).map_err(|e| Error::Serialization(e))
    }

    /// 调用get_token_price工具
    async fn call_get_token_price(&self, arguments: Value) -> Result<Value> {
        let args: PriceArgs = serde_json::from_value(arguments)
            .map_err(|e| Error::invalid_params(format!("Invalid price args: {}", e)))?;

        let result = self.price_service.get_price(args).await?;
        serde_json::to_value(result).map_err(|e| Error::Serialization(e))
    }

    /// 调用swap_tokens工具
    async fn call_swap_tokens(&self, arguments: Value) -> Result<Value> {
        let args: SwapArgs = serde_json::from_value(arguments)
            .map_err(|e| Error::invalid_params(format!("Invalid swap args: {}", e)))?;

        let result = self.swap_service.simulate_swap(args).await?;
        serde_json::to_value(result).map_err(|e| Error::Serialization(e))
    }
}
